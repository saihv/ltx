-- The probe runs inside LuaTeX and reports what the engine knows. It speaks over
-- the engine's own pipes: lines starting with "@@" on stdout, frames on stdin.
--
-- One rule governs this file: observe, never disturb. The probe adds no nodes
-- to any list. It tags material with attributes, which TeX's algorithms ignore,
-- and reads positions from finished pages as they are shipped out.

look = {}

local gate = LTX_GATE -- lines of preamble before \begin{document}

---------------------------------------------------------------------------
-- Events

local escapes = { ['"'] = '\\"', ["\\"] = "\\\\", ["\n"] = "\\n", ["\r"] = "\\r", ["\t"] = "\\t" }

local function quote(s)
  if not utf8.len(s) then
    s = s:gsub("[\128-\255]", function(c) return utf8.char(c:byte()) end)
  end
  return '"' .. s:gsub('[%c"\\]', function(c)
    return escapes[c] or ("\\u%04x"):format(c:byte())
  end) .. '"'
end

local function encode(v)
  local t = type(v)
  if t == "string" then return quote(v) end
  if t == "number" then
    return math.type(v) == "integer" and tostring(v) or ("%.3f"):format(v)
  end
  if t ~= "table" then return tostring(v) end
  local out = {}
  if v[1] ~= nil or next(v) == nil then
    for i, x in ipairs(v) do out[i] = encode(x) end
    return "[" .. table.concat(out, ",") .. "]"
  end
  for k, x in pairs(v) do out[#out + 1] = quote(k) .. ":" .. encode(x) end
  return "{" .. table.concat(out, ",") .. "}"
end

local function emit(kind, event)
  event.event = kind
  io.stdout:write("\n@@event ", encode(event), "\n")
end

local function here(event)
  event.file, event.line = status.filename or "", status.linenumber or 0
  return event
end

---------------------------------------------------------------------------
-- The gate: run the preamble, then wait at \begin{document} for the body

local function receive()
  local body
  io.stdout:write("\n@@parked\n")
  io.stdout:flush()
  while not body do
    local header = io.read("*l")
    if not header then os.exit(0) end -- nobody needs this engine any more
    local verb, size, path = header:match("^(%a+) (%d+) ?(.*)$")
    local bytes = tonumber(size) > 0 and io.read(tonumber(size)) or ""
    if verb == "body" then
      body = bytes
    else
      local f = assert(io.open(path, "wb"))
      f:write(bytes)
      f:close()
    end
  end
  return body
end

local function lines(text)
  return (text:sub(-1) == "\n" and text or text .. "\n"):gmatch("(.-)\r?\n")
end

luatexbase.add_to_callback("open_read_file", function(name)
  luatexbase.remove_from_callback("open_read_file", "look.gate")
  local file = assert(io.open(name, "rb"))
  local source = lines(file:read("*a"))
  file:close()
  local n = 0
  return {
    reader = function()
      n = n + 1
      if n == gate + 1 then source = lines(receive()) end
      return source()
    end,
  }
end, "look.gate")

local parked = false
luatexbase.add_to_callback("start_file", function(category, name)
  if category == 1 and not parked then io.stdout:write("\n@@input ", name, "\n") end
end, "look.inputs")

---------------------------------------------------------------------------
-- Diagnostics

-- Optimal string alignment distance, abandoned once it exceeds `limit`.
local function distance(a, b, limit)
  if math.abs(#a - #b) > limit then return limit + 1 end
  local before, prev, row = {}, {}, {}
  for j = 0, #b do prev[j] = j end
  for i = 1, #a do
    row = { [0] = i }
    local best = i
    for j = 1, #b do
      local same = a:byte(i) == b:byte(j)
      row[j] = math.min(prev[j] + 1, row[j - 1] + 1, prev[j - 1] + (same and 0 or 1))
      if i > 1 and j > 1 and a:byte(i) == b:byte(j - 1) and a:byte(i - 1) == b:byte(j) then
        row[j] = math.min(row[j], before[j - 2] + 1)
      end
      best = math.min(best, row[j])
    end
    if best > limit then return limit + 1 end
    before, prev = prev, row
  end
  return prev[#b]
end

-- The defined commands closest to a misspelt one. TeX's hash table is the
-- only complete list of what this document could have meant.
local function neighbours(name)
  local limit = #name < 5 and 1 or 2
  local found, seen = {}, {}
  for _, source in ipairs { tex.hashtokens(), tex.primitives() } do
    for _, cs in ipairs(source) do
      if not seen[cs] and cs ~= name and cs:find("^%a+$") and token.is_defined(cs) then
        seen[cs] = true
        local d = distance(name, cs, limit)
        if d <= limit then found[#found + 1] = { d, cs } end
      end
    end
  end
  table.sort(found, function(a, b)
    if a[1] ~= b[1] then return a[1] < b[1] end
    return a[2] < b[2]
  end)
  local out = {}
  for i = 1, math.min(3, #found) do
    if found[i][1] == found[1][1] then out[i] = found[i][2] end
  end
  return out
end

-- The message itself is already on stdout, as TeX's own "! ..." line, directly
-- above this event. The reader pairs the two.
luatexbase.add_to_callback("show_error_hook", function()
  local context = status.lasterrorcontext or ""
  local event = here { context = context }
  if (status.lasterrorstring or ""):find("^Undefined control sequence") then
    local name = context:gsub("^%s+", ""):match("^[^\n]*\\(%a+)%s*\n")
    if name then
      event.command = name
      event.similar = neighbours(name)
    end
  end
  emit("error", event)
end, "look.errors")

function look.warning()
  emit("warning", here { message = token.get_macro("ltx@message") })
end

---------------------------------------------------------------------------
-- Structure: which environment, heading or caption owns each piece of a page

local element = luatexbase.new_attribute("look.element")
local mark = luatexbase.new_attribute("look.mark")
local unset = -0x7FFFFFFF

local count, stack, parent, drawn = 0, {}, {}, {}

local function register(event)
  count = count + 1
  event.id = count
  emit("open", here(event))
  return count
end

function look.open(kind)
  local outer = stack[#stack]
  local id = register { kind = kind, parent = outer and outer.id }
  parent[id] = outer and outer.id
  drawn[id] = kind == "tikzpicture"
  stack[#stack + 1] = { id = id, kind = kind }
  tex.setattribute(element, id)
end

function look.close(kind)
  for i = #stack, 1, -1 do
    if stack[i].kind == kind then
      emit("close", here { id = stack[i].id })
      for j = #stack, i, -1 do stack[j] = nil end
      return
    end
  end
end

-- LaTeX announces every heading and caption through \addcontentsline, and
-- writes it with a whatsit. Tagging that whatsit locates it on the page.
function look.contents(list, level)
  local title = token.get_macro("ltx@title") or ""
  if list == "toc" then
    tex.setattribute(mark, register { kind = "heading", level = level, title = title })
  elseif stack[#stack] then
    local owner
    for _, e in ipairs(stack) do
      if e.kind:find("^" .. level) then owner = e.id end
    end
    if owner then emit("caption", { id = owner, title = title }) end
  end
end

function look.contents_done()
  tex.setattribute(mark, unset)
end

---------------------------------------------------------------------------
-- Pages: walk the finished box and note where everything landed

local d = node.direct
local field, subtype = d.getfield, d.getsubtype
local id_of, next_of, list_of = d.getid, d.getnext, d.getlist
local attribute = d.get_attribute
local HLIST, VLIST = node.id("hlist"), node.id("vlist")
local GLYPH, GLUE, KERN = node.id("glyph"), node.id("glue"), node.id("kern")
local RULE, DISC, MATH = node.id("rule"), node.id("disc"), node.id("math")
local MARGIN = node.id("margin_kern")
local LINE, PARFILL = 1, 15
local SHRINKING = 2
local PT = 65536 * 72.27 / 72 -- scaled points per PDF point

local unicode = {}

local function text_of(font_id, char)
  local cache = unicode[font_id]
  if not cache then
    cache = {}
    unicode[font_id] = cache
  end
  local s = cache[char]
  if not s then
    local f = font.getfont(font_id)
    local c = f and f.characters and f.characters[char]
    local hex = c and c.tounicode
    if type(hex) == "table" then
      s = utf8.char(table.unpack(hex))
    elseif type(hex) == "string" and #hex % 4 == 0 and not hex:find("^[dD][89aAbB]") then
      s = hex:gsub("%x%x%x%x", function(h) return utf8.char(tonumber(h, 16)) end)
    elseif char >= 32 and char < 0xE000 then
      s = utf8.char(char)
    else
      s = ""
    end
    cache[char] = s
  end
  return s
end

-- A ligature remembers the letters it was made from.
local punctuation = { ["``"] = "“", ["''"] = "”", ["--"] = "–", ["---"] = "—" }

local spelling
function spelling(n)
  local parts = field(n, "components")
  if not parts then return text_of(d.getfont(n), d.getchar(n)) end
  local s = ""
  while parts do
    if id_of(parts) == GLYPH then s = s .. spelling(parts) end
    parts = next_of(parts)
  end
  return punctuation[s] or s
end

local page -- the page being read

-- Boxes of no width hold things that claim no space, such as the line numbers
-- of a review copy. They belong to no element and no line of text.
local overlaid = 0

local function touch(id, x0, y0, x1, y1)
  while id and overlaid == 0 do
    local b = page.extent[id]
    if not b then
      page.extent[id] = { x0, y0, x1, y1 }
    else
      if x0 < b[1] then b[1] = x0 end
      if y0 < b[2] then b[2] = y0 end
      if x1 > b[3] then b[3] = x1 end
      if y1 > b[4] then b[4] = y1 end
    end
    id = parent[id]
  end
end

local walk_h, walk_v

local function walk_box(n, x, baseline, line)
  local overlay = field(n, "width") == 0 and 1 or 0
  overlaid = overlaid + overlay
  if id_of(n) == HLIST then
    walk_h(n, x, baseline, overlay == 0 and line or nil)
  else
    walk_v(n, x, baseline - field(n, "height"))
  end
  overlaid = overlaid - overlay
end

local function note_mark(n, x, y)
  local m = attribute(n, mark)
  if m and m > 0 and not page.seen[m] then
    page.seen[m] = true
    page.marks[#page.marks + 1] = { id = m, x = x / PT, y = y / PT }
  end
end

local function glyphs(n, x, baseline, box, line)
  while n do
    local kind = id_of(n)
    if kind == GLYPH then
      local w, h, dp = d.getwhd(n)
      local ex = field(n, "expansion_factor")
      if ex and ex ~= 0 then w = w + w * ex / 1000000 end
      touch(attribute(n, element), x, baseline - h, x + w, baseline + dp)
      if line then
        line.text[#line.text + 1] = spelling(n)
        if not line.tag then line.tag, line.line = d.get_synctex_fields(n) end
        line.id = line.id or attribute(n, element)
      end
      x = x + w
    elseif kind == GLUE then
      if line and subtype(n) == PARFILL then
        line.last, line.reach = true, x
      end
      local w = d.effective_glue(n, box)
      if line and w > PT and line.text[#line.text] ~= " " then line.text[#line.text + 1] = " " end
      x = x + w
    elseif kind == KERN then
      x = x + field(n, "kern")
    elseif kind == MARGIN then
      x = x + field(n, "width")
    elseif kind == MATH then
      x = x + field(n, "surround")
    elseif kind == HLIST or kind == VLIST then
      walk_box(n, x, baseline + field(n, "shift"), line)
      x = x + field(n, "width")
    elseif kind == RULE then
      local w, h, dp = d.getwhd(n)
      if h > -1073741824 and dp > -1073741824 then
        touch(attribute(n, element), x, baseline - h, x + w, baseline + dp)
      end
      x = x + w
    elseif kind == DISC then
      local replace = field(n, "replace")
      if replace then x = glyphs(replace, x, baseline, box, line) end
    else
      note_mark(n, x, baseline)
    end
    n = next_of(n)
  end
  return x
end

function walk_h(n, x, baseline, line)
  local width, order = field(n, "width"), field(n, "glue_order")
  local own = subtype(n) == LINE
  if own then line = { text = {} } end

  -- Drawings are made of PDF operators, which have no size. Their boxes do.
  local id = attribute(n, element)
  if drawn[id] and not own and width > 0 then
    touch(id, x, baseline - field(n, "height"), x + width, baseline + field(n, "depth"))
  end

  local reach = glyphs(list_of(n), x, baseline, n, line)

  -- TeX sets a line as tight as it goes and lets the rest stick out. Reading
  -- that from the shipped page, rather than from the log, skips every trial
  -- box that was measured and thrown away.
  local over = reach - x - width
  local rigid = own or field(n, "glue_sign") == SHRINKING
  local excess = rigid and order == 0 and over > tex.hfuzz and over > 0 and over / PT or nil

  if own and #line.text > 0 then
    page.lines[#page.lines + 1] = {
      text = table.concat(line.text):gsub("^%s+", ""):gsub("%s+$", ""),
      x = x / PT, y = baseline / PT, w = width / PT,
      h = field(n, "height") / PT, d = field(n, "depth") / PT,
      reach = ((line.reach or reach) - x) / PT,
      last = line.last, tag = line.tag, line = line.line, element = line.id,
      excess = excess,
    }
  elseif excess then
    page.spills[#page.spills + 1] = {
      x = (x + width) / PT, y = baseline / PT, excess = excess,
      element = attribute(n, element),
    }
  end
end

function walk_v(box, x, y)
  local n = list_of(box)
  while n do
    local kind = id_of(n)
    if kind == HLIST or kind == VLIST then
      y = y + field(n, "height")
      walk_box(n, x + field(n, "shift"), y)
      y = y + field(n, "depth")
    elseif kind == GLUE then
      y = y + d.effective_glue(n, box)
    elseif kind == KERN then
      y = y + field(n, "kern")
    elseif kind == RULE then
      local w, h, dp = d.getwhd(n)
      if w > -1073741824 then touch(attribute(n, element), x, y, x + w, y + h + dp) end
      y = y + h + dp
    else
      note_mark(n, x, y)
    end
    n = next_of(n)
  end
end

local inch = 4736286
local sheets = 0

function look.page(even)
  local box = d.todirect(tex.getbox("ShipoutBox"))
  page = { lines = {}, marks = {}, spills = {}, extent = {}, seen = {} }
  walk_box(box, inch + tex.hoffset, inch + tex.voffset + field(box, "height"))
  sheets = sheets + 1
  local extents = {}
  for id, b in pairs(page.extent) do
    extents[#extents + 1] = { id = id, x0 = b[1] / PT, y0 = b[2] / PT, x1 = b[3] / PT, y1 = b[4] / PT }
  end
  emit("page", {
    number = sheets, folio = token.get_macro("ltx@folio") or "",
    left = (inch + tex.hoffset + tex.getdimen(even and "evensidemargin" or "oddsidemargin")) / PT,
    lines = page.lines, marks = page.marks, spills = page.spills, extents = extents,
  })
end

function look.geometry(two_column)
  local function dim(name) return tex.getdimen(name) / PT end
  emit("geometry", {
    paper_width = tex.pagewidth / PT, paper_height = tex.pageheight / PT,
    top = (inch + tex.voffset) / PT + dim("topmargin") + dim("headheight") + dim("headsep"),
    width = dim("textwidth"), height = dim("textheight"),
    column_width = dim("columnwidth"), leading = tex.baselineskip.width / PT,
    columns = two_column and 2 or 1,
  })
end

---------------------------------------------------------------------------
-- Speak pdfLaTeX. Left alone, LuaLaTeX gives a document written for pdfLaTeX
-- different fonts, and so different line breaks and page counts. This restores
-- pdfLaTeX's defaults: 8-bit encodings, Computer Modern, and accented letters
-- built from the current font instead of looked up in a Unicode one.

local function speak_pdflatex()
  tex.print {
    [[\makeatletter]],
    [[\def\encodingdefault{OT1}\def\rmdefault{cmr}\def\sfdefault{cmss}\def\ttdefault{cmtt}]],
    [[\fontencoding{OT1}\fontfamily{cmr}\selectfont]],
    [[\let\pdfpagewidth\pagewidth\let\pdfpageheight\pageheight\let\pdfoutput\outputmode]],
    [[\protected\def\pdfinfo{\pdfextension info}]],
  }
  local path = kpse.find_file("utf8enc.dfu", "tex")
  for line in path and io.lines(path) or function() end do
    local code, meaning = line:match("^%s*\\DeclareUnicodeCharacter{(%x+)}{(.*)}")
    code = code and tonumber(code, 16)
    if code and code > 127 then
      tex.print(("\\catcode%d=13 "):format(code))
      tex.print(("\\protected\\gdef %s{%s}"):format(utf8.char(code), meaning))
    end
  end
  tex.print([[\makeatother]])
end

if os.getenv("LTX_DIALECT") == "pdflatex" then speak_pdflatex() end

-- For the test that proves looking changes nothing.
if os.getenv("LTX_BLINDFOLD") then return end

---------------------------------------------------------------------------
-- Connect the probe to LaTeX

local kinds = {
  "figure", "figure*", "table", "table*", "wrapfigure", "algorithm", "algorithm*", "listing",
  "equation", "equation*", "align", "align*", "gather", "gather*", "multline", "multline*",
  "theorem", "lemma", "proposition", "corollary", "definition", "remark", "example", "proof",
  "abstract", "thebibliography", "tabular", "tabular*", "tabularx", "tikzpicture", "frame",
}

local latex = {}
for _, kind in ipairs(kinds) do
  latex[#latex + 1] = ([[\AddToHook{env/%s/begin}{\directlua{look.open("%s")}}]]):format(kind, kind)
  latex[#latex + 1] = ([[\AddToHook{env/%s/end}{\directlua{look.close("%s")}}]]):format(kind, kind)
end

latex[#latex + 1] = [[
\expandafter\let\expandafter\ltx@warning\csname GenericWarning \endcsname
\expandafter\def\csname GenericWarning \endcsname#1#2{%
  \begingroup\let\MessageBreak\space\set@display@protect
  \xdef\ltx@message{#2\on@line.}\directlua{look.warning()}\endgroup
  \ltx@warning{#1}{#2}}%
\AddToHook{begindocument/end}{%
  \directlua{look.geometry(\if@twocolumn true\else false\fi)}%
  \let\ltx@contents\addcontentsline
  \def\addcontentsline#1#2#3{%
    \begingroup\protected@xdef\ltx@title{#3}\endgroup
    \directlua{look.contents("#1","#2")}%
    \ltx@contents{#1}{#2}{#3}%
    \directlua{look.contents_done()}}}%
\AddToHook{shipout/before}{\protected@xdef\ltx@folio{\thepage}\directlua{look.page(\if@twoside\ifodd\c@page false\else true\fi\else false\fi)}}%
]]

tex.set_synctex_mode(3) -- source positions on every glyph, not only on boxes
tex.errorcontextlines = 100
for line in lines(table.concat(latex, "\n")) do
  tex.print(luatexbase.registernumber("catcodetable@atletter"), line)
end
