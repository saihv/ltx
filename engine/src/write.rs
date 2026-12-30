//! The PDF file.

use crate::fonts::Fonts;
use crate::paint::{number, paint, Note, Painted, Paints};
use crate::pdf::{Action, Dest, Fit, Object, Page};
use crate::session::{digest, hash};
use crate::tex::*;
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// An object ready to be written.
#[derive(Clone)]
pub enum Body {
    Plain(Vec<u8>),
    /// A dictionary without its brackets, and data that is already as it says.
    Stream(Vec<u8>, Arc<Vec<u8>>),
}

pub fn squeeze(data: &[u8], level: u32) -> Vec<u8> {
    let mut out =
        flate2::write::ZlibEncoder::new(Vec::with_capacity(data.len() / 2 + 64), flate2::Compression::new(level));
    out.write_all(data).and_then(|()| out.finish()).expect("memory is always there")
}

/// Do something for each of many things, on all the processors there are, keeping order.
fn each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(items.len());
    if threads < 2 {
        return items.iter().map(work).collect();
    }
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(items.len())));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut mine = Vec::new();
                while let Some((i, item)) =
                    Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|i| Some((i, items.get(i)?)))
                {
                    mine.push((i, work(item)));
                }
                done.lock().unwrap().extend(mine);
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

/// `(text)`, with what must be escaped. TeX's side has escaped what it meant to.
fn string(text: &[u8]) -> Vec<u8> {
    [b"(", text, b")"].concat()
}

struct Book {
    bodies: BTreeMap<i32, Body>,
    last: i32,
}

impl Book {
    fn reserve(&mut self) -> i32 {
        self.last += 1;
        self.last
    }
    fn add(&mut self, body: Body) -> i32 {
        let n = self.reserve();
        self.bodies.insert(n, body);
        n
    }
    fn plain(&mut self, text: impl Into<Vec<u8>>) -> i32 {
        self.add(Body::Plain(text.into()))
    }
}

// A page's DVI can be identical after a restart even when the page has
// been shipped again. Retain just the preceding PDF's paint results.
#[derive(Clone, Default)]
pub(crate) struct Pages {
    faces: HashMap<i32, usize>,
    settings: (u32, i32, i32),
    entries: Vec<Arc<CachedPage>>,
}

struct CachedPage {
    page: Arc<Page>,
    geometry: Vec<(i32, Option<(bool, [i32; 4])>)>,
    done: Arc<Painted>,
    key: u64,
    data: Arc<Vec<u8>>,
}

// Image bytes are embedded separately, including converted EPS. Painting
// needs only the kind and bounds to compute the placement transform.
fn geometry(pdf: &crate::pdf::Pdf, id: i32) -> Option<(bool, [i32; 4])> {
    pdf.images.get(&id).map(|image| (crate::image::is_pdf(&image.file), image.bounds))
}

impl CachedPage {
    fn matches(&self, page: &Page, pdf: &crate::pdf::Pdf) -> bool {
        self.page.size == page.size
            && self.page.origin == page.origin
            && (std::ptr::eq(&*self.page, page) || self.page.dvi == page.dvi)
            && self.done.literals.iter().all(|(id, bytes)| pdf.text(*id) == bytes)
            && self.geometry.iter().all(|&(id, shape)| geometry(pdf, id) == shape)
    }
}

/// Make the PDF of all that TeX has shipped. Also says what is missing from it.
pub fn pdf(tex: &mut Tex) -> (Vec<u8>, Vec<String>) {
    let mut troubles = Vec::new();
    let level = tex.pdf_int("pdfcompresslevel").clamp(0, 9) as u32;
    let mut book = Book { bodies: BTreeMap::new(), last: tex.pdf.last_object };

    // Fonts first, as painting needs their widths.
    let mut cache = tex.keeper.as_mut().map(|k| std::mem::take(&mut k.cache)).unwrap_or_default();
    let maps = hash(&tex.pdf.maps);
    let mut fonts = match cache.fonts.take() {
        Some((key, fonts)) if key == maps => fonts,
        _ => {
            cache.embedded.clear();
            cache.pages = Pages::default();
            Fonts::new(&tex.host, &tex.pdf.maps)
        }
    };
    let mut faces = HashMap::new();
    for f in 1..=tex.font_ptr {
        if !tex.font_used[f as usize] {
            continue;
        }
        let name = String::from_utf8_lossy(&tex.pool_bytes(tex.font_name[f as usize])).into_owned();
        let mut widths = vec![0; 256];
        for c in tex.font_bc[f as usize]..=tex.font_ec[f as usize] {
            widths[usize::from(c)] = tex.char_wide(f, c.into());
        }
        let (by, spaced) = tex.extra.fonts.get(f as usize).map_or((0, 0), |x| (x.by, x.spaced));
        // Half of the space goes before a letter, half after.
        let quad = tex.font_info[(QUAD_CODE + tex.param_base[f as usize]) as usize].int();
        let shift = (i64::from(quad) * i64::from(spaced) / 2000) as i32;
        faces.insert(f, fonts.face(&tex.host, &name, tex.font_size[f as usize], widths, by, shift));
    }
    troubles.extend(fonts.missing.iter().map(|(f, why)| format!("the letters of the font {f} are missing: {why}")));

    // Paint pages and forms, and squeeze them while at it.
    let state = &tex.pdf;
    let paints = Paints {
        fonts: &fonts,
        faces: &faces,
        pdf: state,
        link_margin: tex.pdf_dimen("pdflinkmargin"),
        dest_margin: tex.pdf_dimen("pdfdestmargin"),
    };
    let all: Vec<&Page> = state.pages.iter().map(|p| &**p).chain(state.forms.values().map(|f| &f.page)).collect();
    // Face indices are stable within a Fonts instance. A map change
    // discarded the entire cache above. Rebuild annotations, resources,
    // destinations and the page tree from current objects on every run.
    let settings = (level, paints.link_margin, paints.dest_margin);
    let reuse = cache.pages.settings == settings && cache.pages.faces == faces;
    let indexed: Vec<_> = all.iter().copied().enumerate().collect();
    let painted = each(&indexed, |&(i, page)| {
        if reuse && i < state.pages.len() {
            if let Some(old) = cache.pages.entries.get(i).filter(|old| old.matches(page, state)) {
                return (old.done.clone(), old.key, old.data.clone());
            }
        }
        let mut done = paint(&paints, page);
        let data = std::mem::take(&mut done.out);
        let key = digest(&data) ^ u64::from(level);
        let data =
            cache.squeezed(key).unwrap_or_else(|| Arc::new(if level > 0 { squeeze(&data, level) } else { data }));
        (Arc::new(done), key, data)
    });
    if tex.keeper.as_ref().is_some_and(|k| k.lasting) {
        let entries = state
            .pages
            .iter()
            .zip(&painted)
            .map(|(page, (done, key, data))| {
                let geometry = done.objects.iter().map(|&id| (id, geometry(state, id))).collect();
                Arc::new(CachedPage { page: page.clone(), geometry, done: done.clone(), key: *key, data: data.clone() })
            })
            .collect();
        cache.pages = Pages { settings, faces: faces.clone(), entries };
    }
    cache.keep(painted.iter().map(|p| (p.1, p.2.clone())));

    // Font programs, with only what was used.
    let mut used: BTreeMap<usize, [bool; 256]> = BTreeMap::new();
    for (done, ..) in &painted {
        for (&program, chars) in &done.programs {
            let all = used.entry(program).or_insert([false; 256]);
            all.iter_mut().zip(chars).for_each(|(a, c)| *a |= c);
        }
    }
    for (f, chars) in &state.included {
        if let Some(crate::fonts::Shapes::Real(program)) = faces.get(f).map(|&i| &fonts.faces[i].shapes) {
            let all = used.entry(*program).or_insert([false; 256]);
            chars.iter().for_each(|&c| all[usize::from(c)] = true);
        }
    }
    let mut programs: Vec<(usize, [bool; 256])> = used.into_iter().collect();
    programs.sort_by_key(|p| &fonts.programs[p.0].tfm);
    let embedded = each(&programs, |(i, used)| {
        if let Some(same) = cache.embedded.get(&(*i, *used)) {
            return Ok(same.clone());
        }
        let mut font = fonts.programs[*i].embed(used)?;
        if level > 0 {
            font.letters.iter_mut().for_each(|l| *l = squeeze(l, level));
        }
        let file = if level > 0 { squeeze(&font.file, level) } else { font.file.clone() };
        Ok::<_, String>(Arc::new((font, Arc::new(file))))
    });
    cache.embedded = programs.iter().zip(&embedded).filter_map(|(p, e)| Some((*p, e.as_ref().ok()?.clone()))).collect();
    let filter = if level > 0 { "/Filter /FlateDecode " } else { "" };
    let map_unicode = tex.pdf_int("pdfgentounicode") > 0;
    let mut font_objects = HashMap::new();
    for ((program, used), made) in programs.iter().zip(embedded) {
        let object = match made {
            Ok(made) => {
                let (font, file) = &*made;
                let first = used.iter().position(|&u| u).unwrap_or(0);
                let last = used.iter().rposition(|&u| u).unwrap_or(0);
                let mut widths = format!("/FirstChar {first} /LastChar {last} /Widths [");
                for c in first..=last {
                    let wide = if used[c] { fonts.programs[*program].widths[c] } else { 0.0 };
                    widths += &format!("{wide} ");
                }
                let mut encoding = String::new();
                if font.differences {
                    let mut previous = None;
                    let mut list = String::new();
                    for (c, glyph) in &font.glyphs {
                        if previous.is_none_or(|p: u8| p.wrapping_add(1) != *c) {
                            list += &format!(" {c}");
                        }
                        list += &format!("/{glyph}");
                        previous = Some(*c);
                    }
                    let n = book.plain(format!("<< /Type /Encoding /Differences [{list} ] >>"));
                    encoding = format!("/Encoding {n} 0 R ");
                }
                if map_unicode {
                    let map = to_unicode(&font.name, &font.glyphs, &state.unicode);
                    let n = book
                        .add(Body::Stream(filter.into(), Arc::new(if level > 0 { squeeze(&map, level) } else { map })));
                    encoding += &format!("/ToUnicode {n} 0 R ");
                }
                if !font.letters.is_empty() {
                    let mut letters = String::new();
                    for (letter, (_, glyph)) in font.letters.iter().zip(&font.glyphs) {
                        let n = book.add(Body::Stream(filter.into(), Arc::new(letter.clone())));
                        letters += &format!("/{glyph} {n} 0 R ");
                    }
                    let object = book.plain(format!(
                        "<< /Type /Font /Subtype /Type3 /Name /{} /FontMatrix [0.001 0 0 0.001 0 0] /FontBBox [{}] \
                         /Resources << /ProcSet [/PDF /ImageB] >> {widths}] {encoding}/CharProcs << {letters}>> >>",
                        fonts.programs[*program].label(),
                        font.descriptor
                    ));
                    font_objects.insert(*program, object);
                    continue;
                }
                let lengths: String =
                    font.lengths.iter().enumerate().map(|(i, l)| format!("/Length{} {l} ", i + 1)).collect();
                let file = book.add(Body::Stream(format!("{filter}{lengths}").into(), file.clone()));
                let descriptor = book.plain(format!(
                    "<< /Type /FontDescriptor /FontName /{} {} {} {file} 0 R >>",
                    font.name, font.descriptor, font.key
                ));
                book.plain(format!(
                    "<< /Type /Font /Subtype {} /BaseFont /{} {widths}] {encoding}/FontDescriptor {descriptor} 0 R >>",
                    font.subtype, font.name
                ))
            }
            Err(why) => {
                troubles.push(why);
                book.plain("<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman >>")
            }
        };
        font_objects.insert(*program, object);
    }

    let preview = tex.keeper.as_ref().is_some_and(|k| k.preview);
    let mut images = HashMap::new();
    for (&n, image) in &state.images {
        let key = digest(&image.file) ^ hash((&image.attr, image.page, level, preview));
        let made = match cache.images.get(&key) {
            Some(made) => made.clone(),
            None => match crate::image::bodies(image, level, preview) {
                Ok(made) => Arc::new(made),
                Err(why) => {
                    troubles.push(why);
                    continue;
                }
            },
        };
        let numbers: Vec<i32> = (0..made.len()).map(|i| if i == 0 { n } else { book.reserve() }).collect();
        for (i, body) in made.iter().enumerate() {
            book.bodies.insert(numbers[i], with_numbers(body, &numbers));
        }
        images.insert(key, made);
    }
    cache.images = images;

    // Pages, a few to a branch of their tree.
    let resources = |done: &Painted, own: &[u8]| {
        let mut r = Vec::from("/Resources << ");
        let mut programs: Vec<_> = done.programs.keys().collect();
        programs.sort_by_key(|p| &fonts.programs[**p].tfm);
        if !programs.is_empty() {
            r.extend(b"/Font << ");
            programs
                .iter()
                .for_each(|p| r.extend(format!("/{} {} 0 R ", fonts.programs[**p].label(), font_objects[p]).bytes()));
            r.extend(b">> ");
        }
        if !done.objects.is_empty() {
            r.extend(b"/XObject << ");
            done.objects.iter().for_each(|n| r.extend(format!("/X{n} {n} 0 R ").bytes()));
            r.extend(b">> ");
        }
        r.extend(b"/ProcSet [ /PDF /Text /ImageC ] ");
        r.extend(own);
        r.extend(b" >> ");
        r
    };
    let mut painted = painted.into_iter();
    let page_objects: Vec<i32> = state.pages.iter().map(|p| p.object).collect();
    let branches: Vec<i32> = page_objects.chunks(32).map(|_| book.reserve()).collect();
    let mut dests: BTreeMap<Dest, (usize, usize, [i64; 4])> = BTreeMap::new();
    for (i, page) in state.pages.iter().enumerate() {
        let (done, _, data) = painted.next().unwrap();
        let content = book.add(Body::Stream(filter.into(), data));
        let mut dict = Vec::from("<< /Type /Page ");
        dict.extend(format!("/Contents {content} 0 R ").bytes());
        dict.extend(resources(&done, &page.resources));
        dict.extend(b"/MediaBox [0 0 ");
        dict.extend(bp(page.size.0));
        dict.push(b' ');
        dict.extend(bp(page.size.1));
        dict.extend(format!("] /Parent {} 0 R ", branches[i / 32]).bytes());
        dict.extend(&page.attr);
        if !done.notes.is_empty() {
            dict.extend(b" /Annots [ ");
            for note in &done.notes {
                let mut body = Vec::from("<< /Type /Annot ");
                let (object, bounds) = match note {
                    Note::Annot { object, text, bounds } => {
                        body.extend(state.text(*text));
                        (*object, bounds)
                    }
                    Note::Link { link, first, bounds } => {
                        let link = &state.links[*link as usize];
                        body.extend(&link.attr);
                        body.push(b' ');
                        match &link.action {
                            Action::User(text) => body.extend(text),
                            action => {
                                body.extend(b"/Subtype /Link /A ");
                                body.extend(act(action, &page_objects));
                            }
                        }
                        (if *first { link.object } else { book.reserve() }, bounds)
                    }
                };
                body.extend(b" /Rect [");
                for &b in bounds {
                    number(&mut body, b);
                    body.push(b' ');
                }
                body.extend(b"] >>");
                book.bodies.insert(object, Body::Plain(body));
                dict.extend(format!("{object} 0 R ").bytes());
            }
            dict.push(b']');
        }
        dict.extend(b" >>");
        book.bodies.insert(page.object, Body::Plain(dict));
        for &(dest, at) in &done.dests {
            dests.entry(state.dests[dest as usize].0.clone()).or_insert((i, dest as usize, at));
        }
    }
    for (&n, form) in &state.forms {
        let (done, _, data) = painted.next().unwrap();
        let mut dict = Vec::from("/Type /XObject /Subtype /Form /BBox [0 0 ");
        dict.extend(bp(form.page.size.0));
        dict.push(b' ');
        dict.extend(bp(form.page.size.1));
        dict.extend(b"] /FormType 1 /Matrix [1 0 0 1 0 0] ");
        dict.extend(&form.page.attr);
        dict.push(b' ');
        dict.extend(resources(&done, &form.page.resources));
        dict.extend(filter.bytes());
        book.bodies.insert(n, Body::Stream(dict, data));
    }
    let root = book.reserve();
    for (pages, branch) in page_objects.chunks(32).zip(&branches) {
        let kids: String = pages.iter().map(|p| format!("{p} 0 R ")).collect();
        let node = format!("<< /Type /Pages /Count {} /Kids [ {kids}] /Parent {root} 0 R >>", pages.len());
        book.bodies.insert(*branch, Body::Plain(node.into()));
    }
    let kids: String = branches.iter().map(|b| format!("{b} 0 R ")).collect();
    let mut node = Vec::from(format!("<< /Type /Pages /Count {} /Kids [ {kids}] ", page_objects.len()));
    let state_attr = tex.pdf_toks(0);
    let state = &tex.pdf;
    node.extend(state_attr);
    node.extend(b" >>");
    book.bodies.insert(root, Body::Plain(node));

    // Names of places.
    let place = |(page, dest, at): &(usize, usize, [i64; 4])| {
        let mut out = Vec::from(format!("[{} 0 R ", page_objects[*page]));
        let view: (&str, Vec<i64>) = match &state.dests[*dest].1 {
            Fit::Xyz(zoom) => {
                out.extend(b"/XYZ ");
                number(&mut out, at[0]);
                out.push(b' ');
                number(&mut out, at[1]);
                out.extend(
                    if *zoom > 0 { format!(" {}]", f64::from(*zoom) / 1000.0) } else { " null]".into() }.bytes(),
                );
                return out;
            }
            Fit::R(_) => ("/FitR", vec![at[0], at[2], at[0], at[3]]),
            Fit::Bh => ("/FitBH", vec![at[1]]),
            Fit::Bv => ("/FitBV", vec![at[0]]),
            Fit::B => ("/FitB", vec![]),
            Fit::H => ("/FitH", vec![at[1]]),
            Fit::V => ("/FitV", vec![at[0]]),
            Fit::Page => ("/Fit", vec![]),
        };
        out.extend(view.0.bytes());
        for v in view.1 {
            out.push(b' ');
            number(&mut out, v);
        }
        out.push(b']');
        out
    };
    let mut names = state.names.clone();
    let named: Vec<(&Vec<u8>, Vec<u8>)> =
        dests.iter().filter_map(|(d, at)| if let Dest::Name(n) = d { Some((n, place(at))) } else { None }).collect();
    if !named.is_empty() {
        let mut leaves = Vec::new();
        for part in named.chunks(64) {
            let (first, last) = (string(part[0].0), string(part[part.len() - 1].0));
            let mut leaf = [&b"<< /Limits ["[..], &first, &last, b"] /Names ["].concat();
            for (name, place) in part {
                leaf.extend(string(name));
                leaf.extend(place);
            }
            leaf.extend(b"] >>");
            leaves.push(book.plain(leaf));
        }
        let kids: String = leaves.iter().map(|l| format!("{l} 0 R ")).collect();
        let n = book.plain(format!("<< /Kids [ {kids}] >>"));
        names.extend(format!(" /Dests {n} 0 R").bytes());
    }
    // Numbered places are given in full wherever they are wanted.
    let numbered: HashMap<i32, Vec<u8>> =
        dests.iter().filter_map(|(d, at)| if let Dest::Number(n) = d { Some((*n, place(at))) } else { None }).collect();
    if !numbered.is_empty() {
        for body in book.bodies.values_mut() {
            if let Body::Plain(text) = body {
                resolve(text, &numbered);
            }
        }
    }

    let mut catalog = Vec::from(format!("<< /Type /Catalog /Pages {root} 0 R "));
    if !names.is_empty() {
        let n = book.plain([b"<< ", &names[..], b" >>"].concat());
        catalog.extend(format!("/Names {n} 0 R ").bytes());
    }
    if let Some(outlines) = outlines(&mut book, state, &page_objects, &numbered) {
        catalog.extend(format!("/Outlines {outlines} 0 R ").bytes());
    }
    if let Some(action) = &state.open {
        catalog.extend(b"/OpenAction ");
        let mut text = act(action, &page_objects);
        resolve(&mut text, &numbered);
        catalog.extend(text);
        catalog.push(b' ');
    }
    catalog.extend(&state.catalog);
    catalog.extend(b" >>");
    let catalog = book.plain(catalog);

    for (&n, object) in &state.objects {
        let body = match object {
            Object::Plain(text) => Body::Plain(text.clone()),
            Object::Stream { attr, data } if level > 0 && crate::fonts::find(attr, b"/Filter").is_none() => {
                Body::Stream([&attr[..], b" ", filter.as_bytes()].concat(), Arc::new(squeeze(data, level)))
            }
            Object::Stream { attr, data } => Body::Stream(attr.clone(), Arc::new(data.clone())),
        };
        book.bodies.insert(n, body);
    }

    let mut info = Vec::from("<< ");
    let said = |key: &str| crate::fonts::find(&state.info, key.as_bytes()).is_some();
    if !said("/Producer") {
        info.extend(b"/Producer (ltx) ");
    }
    if !said("/Creator") {
        info.extend(b"/Creator (TeX) ");
    }
    if tex.pdf_int("pdfinfoomitdate") == 0 {
        let now = tex.host.date(None);
        for key in ["/CreationDate", "/ModDate"] {
            if !said(key) {
                info.extend(format!("{key} ({now}) ").bytes());
            }
        }
    }
    info.extend(&state.info);
    info.extend(b" >>");
    let info = book.plain(info);
    let minor = tex.pdf_int("pdfminorversion").clamp(0, 9);
    let major = tex.pdf_int("pdfmajorversion").max(1);
    let packed = tex.pdf_int("pdfobjcompresslevel") > 0 && (major > 1 || minor >= 5) && level > 0;
    let trailer = [format!("/Root {catalog} 0 R /Info {info} 0 R ").as_bytes(), &state.trailer].concat();
    cache.fonts = Some((maps, fonts));
    if let Some(keeper) = &mut tex.keeper {
        keeper.cache = cache;
    }
    (serialize(book, &format!("{major}.{minor}"), packed, level, &trailer), troubles)
}

/// Fill in the numbers of the objects that parts of an image refer to by their place.
fn with_numbers(body: &Body, numbers: &[i32]) -> Body {
    let fill = |text: &Vec<u8>| {
        let mut out = Vec::with_capacity(text.len());
        for (i, part) in text.split(|&b| b == 2).enumerate() {
            match std::str::from_utf8(part).ok().and_then(|p| p.parse::<usize>().ok()).and_then(|p| numbers.get(p)) {
                Some(n) if i % 2 == 1 => out.extend(n.to_string().bytes()),
                _ => out.extend(part),
            }
        }
        out
    };
    match body {
        Body::Plain(text) => Body::Plain(fill(text)),
        Body::Stream(dict, data) => Body::Stream(fill(dict), data.clone()),
    }
}

fn bp(sp: i32) -> Vec<u8> {
    let mut out = Vec::new();
    number(&mut out, (f64::from(sp) / 65.78176).round() as i64);
    out
}

/// An action as a dictionary. A numbered place is left as a mark for `resolve`.
fn act(action: &Action, pages: &[i32]) -> Vec<u8> {
    let far = |file: &Option<Vec<u8>>| match file {
        Some(file) => [&b"/S /GoToR /F "[..], &string(file)].concat(),
        None => b"/S /GoTo".to_vec(),
    };
    match action {
        Action::User(text) => text.clone(),
        Action::GoTo { file, dest, new_window } => {
            let place = match dest {
                Dest::Name(name) => string(name),
                Dest::Number(n) => format!("\x01{n}\x01").into_bytes(),
            };
            let window = new_window.map_or(String::new(), |w| format!(" /NewWindow {w}"));
            [&b"<< "[..], &far(file), b" /D ", &place, window.as_bytes(), b" >>"].concat()
        }
        Action::Page { file, page, view } => {
            let page = match file {
                Some(_) => (page - 1).to_string(),
                None => format!("{} 0 R", pages.get((*page - 1).max(0) as usize).or(pages.last()).unwrap_or(&0)),
            };
            [&b"<< "[..], &far(file), b" /D [", page.as_bytes(), b" ", view, b"] >>"].concat()
        }
    }
}

fn resolve(text: &mut Vec<u8>, places: &HashMap<i32, Vec<u8>>) {
    while let Some(start) = text.iter().position(|&b| b == 1) {
        let Some(length) = text[start + 1..].iter().position(|&b| b == 1) else { return };
        let number = std::str::from_utf8(&text[start + 1..start + 1 + length]).ok().and_then(|n| n.parse().ok());
        let place = number.and_then(|n: i32| places.get(&n)).cloned().unwrap_or(b"[0 /Fit]".to_vec());
        text.splice(start..start + length + 2, place);
    }
}

/// The tree of bookmarks. Each says how many follow that belong to it; fewer than none
/// if it is to be shown closed.
fn outlines(book: &mut Book, state: &crate::pdf::Pdf, pages: &[i32], places: &HashMap<i32, Vec<u8>>) -> Option<i32> {
    let items = &state.outlines;
    if items.is_empty() {
        return None;
    }
    let root = book.reserve();
    // Parents, by counting down how many children each one still expects.
    let mut parent = vec![usize::MAX; items.len()];
    let mut open: Vec<(usize, i32)> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        while open.last().is_some_and(|o| o.1 == 0) {
            open.pop();
        }
        if let Some(o) = open.last_mut() {
            parent[i] = o.0;
            o.1 -= 1;
        }
        if item.count != 0 {
            open.push((i, item.count.abs()));
        }
    }
    let children = |p: usize| -> Vec<usize> { (0..items.len()).filter(|&i| parent[i] == p).collect() };
    let mut family: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, &p) in parent.iter().enumerate() {
        family.entry(p).or_default().push(i);
    }
    let mut shown = vec![0i32; items.len()];
    for i in (0..items.len()).rev() {
        let kids = family.get(&i).cloned().unwrap_or_default();
        shown[i] = kids.iter().map(|&k| 1 + if items[k].count > 0 { shown[k] } else { 0 }).sum();
    }
    for (i, item) in items.iter().enumerate() {
        let siblings = &family[&parent[i]];
        let at = siblings.iter().position(|&s| s == i).unwrap();
        let up = items.get(parent[i]).map_or(root, |p| p.object);
        let mut body = [&b"<< /Title "[..], &string(&item.title), format!(" /Parent {up} 0 R ").as_bytes()].concat();
        if at > 0 {
            body.extend(format!("/Prev {} 0 R ", items[siblings[at - 1]].object).bytes());
        }
        if let Some(&next) = siblings.get(at + 1) {
            body.extend(format!("/Next {} 0 R ", items[next].object).bytes());
        }
        if let Some(kids) = family.get(&i) {
            let count = if item.count < 0 { -shown[i] } else { shown[i] };
            let (first, last) = (items[kids[0]].object, items[kids[kids.len() - 1]].object);
            body.extend(format!("/First {first} 0 R /Last {last} 0 R /Count {count} ").bytes());
        }
        body.extend(b"/A ");
        body.extend(act(&item.action, pages));
        body.push(b' ');
        body.extend(&item.attr);
        body.extend(b" >>");
        resolve(&mut body, places);
        book.bodies.insert(item.object, Body::Plain(body));
    }
    let top = children(usize::MAX);
    let count: i32 = top.iter().map(|&k| 1 + if items[k].count > 0 { shown[k] } else { 0 }).sum();
    let (first, last) = (items[top[0]].object, items[top[top.len() - 1]].object);
    book.bodies.insert(
        root,
        Body::Plain(format!("<< /Type /Outlines /First {first} 0 R /Last {last} 0 R /Count {count} >>").into()),
    );
    Some(root)
}

/// What each character means, so that text can be found and copied.
fn to_unicode(name: &str, glyphs: &[(u8, String)], known: &HashMap<Vec<u8>, Vec<u8>>) -> Vec<u8> {
    let hex = |code: u32| {
        char::from_u32(code).map(|c| c.encode_utf16(&mut [0; 2]).iter().map(|u| format!("{u:04X}")).collect::<String>())
    };
    let meaning = |glyph: &str| -> Option<String> {
        if let Some(code) = known.get(glyph.as_bytes()) {
            let codes = String::from_utf8_lossy(code)
                .split_whitespace()
                .map(|c| u32::from_str_radix(c, 16).ok().and_then(hex))
                .collect::<Option<Vec<_>>>()?;
            return Some(codes.concat());
        }
        let digits = glyph.strip_prefix("uni").or(glyph.strip_prefix('u'))?;
        u32::from_str_radix(digits, 16).ok().and_then(hex)
    };
    let pairs: Vec<String> =
        glyphs.iter().filter_map(|(c, g)| meaning(g).map(|m| format!("<{c:02X}> <{m}>"))).collect();
    let mut out = format!(
        "%!PS-Adobe-3.0 Resource-CMap\n/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
         /CIDSystemInfo << /Registry (TeX) /Ordering ({name}) /Supplement 0 >> def\n/CMapName /TeX-{name} def\n/CMapType 2 def\n\
         1 begincodespacerange\n<00> <FF>\nendcodespacerange\n"
    );
    for part in pairs.chunks(100) {
        out += &format!("{} beginbfchar\n{}\nendbfchar\n", part.len(), part.join("\n"));
    }
    out += "endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n";
    out.into()
}

fn serialize(mut book: Book, version: &str, packed: bool, level: u32, trailer: &[u8]) -> Vec<u8> {
    let mut out = format!("%PDF-{version}\n%\u{e2}\u{e3}\u{cf}\u{d3}\n").into_bytes();
    let mut places: BTreeMap<i32, (u8, usize, usize)> = BTreeMap::new();
    if packed {
        let mut plain = Vec::new();
        for (n, body) in std::mem::take(&mut book.bodies) {
            match body {
                Body::Plain(text) => plain.push((n, text)),
                stream => drop(book.bodies.insert(n, stream)),
            }
        }
        let parts: Vec<&[(i32, Vec<u8>)]> = plain.chunks(200).collect();
        let squeezed = each(&parts, |part| {
            let (mut index, mut data) = (String::new(), Vec::new());
            for (n, text) in *part {
                index += &format!("{n} {} ", data.len());
                data.extend(text);
                data.push(b'\n');
            }
            (index.len(), squeeze(&[index.as_bytes(), &data].concat(), level))
        });
        for (part, (first, data)) in parts.iter().zip(squeezed) {
            let dict = format!("/Type /ObjStm /N {} /First {first} /Filter /FlateDecode ", part.len());
            let n = book.add(Body::Stream(dict.into(), Arc::new(data)));
            part.iter().enumerate().for_each(|(i, (m, _))| {
                places.insert(*m, (2, n as usize, i));
            });
        }
    }
    for (n, body) in &book.bodies {
        places.insert(*n, (1, out.len(), 0));
        out.extend(format!("{n} 0 obj\n").bytes());
        match body {
            Body::Plain(text) => out.extend(text),
            Body::Stream(dict, data) => {
                out.extend(b"<< ");
                out.extend(dict);
                out.extend(format!(" /Length {} >>\nstream\n", data.len()).bytes());
                out.extend(&**data);
                out.extend(b"\nendstream");
            }
        }
        out.extend(b"\nendobj\n");
    }
    let id = crate::md5::hex(&out[..out.len().min(1 << 16)]);
    let start = out.len();
    if packed {
        let n = book.last + 1;
        places.insert(n, (1, start, 0));
        let mut table = Vec::new();
        for i in 0..=n {
            let (kind, a, b) = places.get(&i).copied().unwrap_or((0, 0, 0));
            table.push(kind);
            table.extend(&(a as u32).to_be_bytes());
            table.extend(&(b as u16).to_be_bytes());
        }
        let table = squeeze(&table, level);
        out.extend(format!("{n} 0 obj\n<< /Type /XRef /Size {} /W [1 4 2] /ID [<{id}> <{id}>] ", n + 1).bytes());
        out.extend(trailer);
        out.extend(format!(" /Filter /FlateDecode /Length {} >>\nstream\n", table.len()).bytes());
        out.extend(table);
        out.extend(b"\nendstream\nendobj\n");
    } else {
        out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", book.last + 1).bytes());
        for i in 1..=book.last {
            let line =
                places.get(&i).map_or("0000000000 65535 f \n".to_string(), |p| format!("{:010} 00000 n \n", p.1));
            out.extend(line.bytes());
        }
        out.extend(format!("trailer\n<< /Size {} /ID [<{id}> <{id}>] ", book.last + 1).bytes());
        out.extend(trailer);
        out.extend(b" >>\n");
    }
    out.extend(format!("startxref\n{start}\n%%EOF\n").bytes());
    out
}

#[test]
fn reuses_paint_only_when_the_page_and_its_inputs_agree() {
    use crate::host::Folder;
    use crate::primitives::{Node, DVI_NODE};
    let mut tex = Tex::latex(Arc::new(Folder(".".into())));
    let mut keeper = Box::<crate::session::Keeper>::default();
    keeper.lasting = true;
    tex.keeper = Some(keeper);
    let literal = tex.pdf.keep(b"1 0 0 rg".to_vec());
    let mut dvi = vec![DVI_NODE as u8, Node::Literal as u8];
    dvi.extend(literal.to_be_bytes());
    dvi.extend([0; 24]);
    for n in 1..=3 {
        let object = tex.pdf.page_object(n);
        tex.pdf.pages.push(Arc::new(Page { object, dvi: dvi.clone(), size: (10000, 10000), ..Page::default() }));
    }
    let render = |tex: &mut Tex| {
        pdf(tex);
        let pages = &tex.keeper.as_ref().unwrap().cache.pages.entries;
        pages.iter().map(|p| p.done.clone()).collect::<Vec<_>>()
    };
    let first = render(&mut tex);
    Arc::make_mut(&mut tex.pdf.pages[1]).dvi.push(138);
    // Same DVI shipped again after the edit, with a different allocation.
    tex.pdf.pages[2] = Arc::new((*tex.pdf.pages[2]).clone());
    let second = render(&mut tex);
    assert!(Arc::ptr_eq(&first[0], &second[0]));
    assert!(!Arc::ptr_eq(&first[1], &second[1]));
    assert!(Arc::ptr_eq(&first[2], &second[2]));
    let mut changed = crate::pdf::Pdf::default();
    assert_eq!(changed.keep(b"0 1 0 rg".to_vec()), literal);
    let entry = &tex.keeper.as_ref().unwrap().cache.pages.entries[0];
    assert!(!entry.matches(&tex.pdf.pages[0], &changed));
}
