//! Knuth's torture test for TeX, and the one for e-TeX.
//!
//! Every file in `trip/` is his, except `trip.tfm`, made from his `trip.pl` by
//! PLtoTF, and `trip.dvi`, which DVItype turns into his `trip.typ`. The logs in
//! `etrip/` are ours, compared by hand with the published ones, which are older than
//! the test they belong to. TeX runs twice, once to make a format and once to use it,
//! in a world that exists only in memory.
//!
//! His logs were made with glue ratios in single precision. With `--features single`
//! ours are the same to the last byte; in double precision, the default and what TeX
//! uses everywhere today, a few very large ratios print differently in the last digit.

use engine::{File, Host, Kind, Sizes, Tex, World};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Memory {
    files: Mutex<HashMap<String, Arc<[u8]>>>,
    typed: Mutex<VecDeque<&'static str>>,
    said: Mutex<Vec<u8>>,
}

impl World for Memory {
    fn read(&self, name: &str, _: Kind) -> Option<File> {
        self.files.lock().unwrap().get(name).cloned().map(|bytes| File { name: name.into(), bytes })
    }
    fn write(&self, name: &str, bytes: &[u8]) -> bool {
        self.files.lock().unwrap().insert(name.into(), bytes.into());
        true
    }
    fn ask(&self) -> Option<Vec<u8>> {
        self.typed.lock().unwrap().pop_front().map(Into::into)
    }
    fn say(&self, bytes: &[u8]) {
        self.said.lock().unwrap().extend(bytes);
    }
}

impl Memory {
    fn get(&self, name: &str) -> Arc<[u8]> {
        self.files.lock().unwrap()[name].clone()
    }
}

fn run(world: &Arc<Memory>, typed: &[&'static str]) -> i32 {
    world.typed.lock().unwrap().extend(typed);
    world.said.lock().unwrap().clear();
    Tex::new(Host::new(world.clone()), Sizes::torture()).go()
}

/// Whether two lines agree, allowing for the precision of a glue ratio.
fn agree(ours: &str, his: &str) -> bool {
    let split = |line: &str| -> Option<(String, f64, String)> {
        let (before, rest) = line.split_once("glue set ")?;
        let end = rest.find(|c: char| !"0123456789.- ".contains(c)).unwrap_or(rest.len());
        Some((before.into(), rest[..end].replace(' ', "").parse().ok()?, rest[end..].into()))
    };
    // What e-TeX changes even in compatibility mode: its name, and how many strings
    // and control sequences there is room for.
    let counts = [
        "TeX, Version",
        " strings of total length",
        " strings out of",
        " string characters out of",
        " control sequences out of",
    ];
    ours == his
        || counts.iter().any(|c| ours.contains(c) && his.contains(c))
        || !cfg!(feature = "single")
            && split(ours)
                .zip(split(his))
                .is_some_and(|(a, b)| a.0 == b.0 && a.2 == b.2 && (a.1 - b.1).abs() <= b.1.abs() * 1e-7)
}

fn same_text(name: &str, ours: &[u8], his: &[u8]) {
    let (ours, his) = (String::from_utf8_lossy(ours), String::from_utf8_lossy(his));
    let (ours, his): (Vec<_>, Vec<_>) = (ours.trim_end().lines().collect(), his.trim_end().lines().collect());
    for (n, (a, b)) in ours.iter().zip(&his).enumerate() {
        assert!(agree(a, b), "{name}, line {}:\n ours {a}\n  his {b}", n + 1);
    }
    assert_eq!(ours.len(), his.len(), "{name} has another length");
}

#[test]
fn trip() {
    let world = Arc::new(Memory::default());
    world.write("trip.tex", include_bytes!("trip/trip.tex"));
    world.write("trip.tfm", include_bytes!("trip/trip.tfm"));

    run(&world, &["", "\\input trip"]);
    same_text("tripin.log", &world.get("trip.log"), include_bytes!("trip/tripin.log"));

    run(&world, &[" &trip  trip "]);
    same_text("trip.log", &world.get("trip.log"), include_bytes!("trip/trip.log"));
    same_text("tripos.tex", &world.get("tripos.tex"), include_bytes!("trip/tripos.tex"));

    // His record of the terminal also shows what he typed.
    let said = String::from_utf8(world.said.lock().unwrap().clone()).unwrap();
    same_text("trip.fot", said.replacen("**", "** &trip  trip \n", 1).as_bytes(), include_bytes!("trip/trip.fot"));

    same_dvi(&world.get("trip.dvi"), include_bytes!("trip/trip.dvi"));
}

fn same_dvi(ours: &[u8], his: &[u8]) {
    let differ = ours.iter().zip(his).filter(|(a, b)| a != b).count();
    assert_eq!(ours.len(), his.len());
    assert!(differ <= if cfg!(feature = "single") { 0 } else { 3 }, "{differ} bytes of DVI differ");
}

#[test]
fn etrip() {
    let world = Arc::new(Memory::default());
    world.write("etrip.tex", include_bytes!("etrip/etrip.tex"));
    world.write("etrip.tfm", include_bytes!("etrip/etrip.tfm"));
    run(&world, &["*etrip"]);
    same_text("etripin.log", &world.get("etrip.log"), include_bytes!("etrip/etripin.log"));
    run(&world, &["&etrip etrip"]);
    same_text("etrip.log", &world.get("etrip.log"), include_bytes!("etrip/etrip.log"));
    same_text("etrip.out", &world.get("etrip.out"), include_bytes!("etrip/etrip.out"));
    same_text("etrip.fot", &world.said.lock().unwrap(), include_bytes!("etrip/etrip.fot"));
    same_dvi(&world.get("etrip.dvi"), include_bytes!("etrip/etrip.dvi"));
}
