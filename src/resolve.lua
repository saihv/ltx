-- TeX asks for files by name. This passes each question to ltx, which answers
-- with a path, downloading the package that holds the file if it has to.
--
-- TeX therefore sees all of TeX Live, whatever is on the disk. No search paths,
-- no filename databases, no installing.

local answers = {}

-- A package with fonts comes with maps, which say how to find their outlines.
-- LuaTeX cannot take a map while it is reading another, so they queue.
local maps, waiting, reading = {}, {}, false

local function load_maps(list)
  if tex.formatname == "" then return end -- no fonts are drawn while LaTeX compiles
  for map in list:gmatch("[^,]+") do
    if not maps[map] then
      maps[map] = true
      waiting[#waiting + 1] = map
    end
  end
  if reading then return end
  reading = true
  while #waiting > 0 do pdf.mapfile("+" .. table.remove(waiting, 1)) end
  reading = false
end

local function ask(name)
  local answer = answers[name]
  if answer == nil then
    io.stdout:write("\n@@need ", name, "\n")
    io.stdout:flush()
    local path, list = (io.read("*l") or ""):match("^([^\t]*)\t?(.*)$")
    answer = path ~= "" and path
    answers[name] = answer
    load_maps(list)
  end
  return answer or nil
end

-- The project comes first, then TeX Live.
local function find(name, extensions)
  for _, extension in ipairs(extensions) do
    if name ~= "" and lfs.isfile(name .. extension) then return name .. extension end
  end
  if name == "" or name:find("^[/~]") or name:find("^%a:") or name:find("^%.%.?/") then return nil end
  for _, extension in ipairs(extensions) do
    local path = ask(name .. extension)
    if path then return path end
  end
end

local function finder(...)
  local extensions = { ... }
  return function(name) return find(name, extensions) end
end

local kinds = {
  tex = { "", ".tex" }, lua = { "", ".lua" }, texmfscripts = { "", ".lua" },
  tfm = { ".tfm", "" }, ofm = { ".ofm", ".tfm", "" }, vf = { ".vf", "" }, ovf = { ".ovf", "" },
  map = { "", ".map" }, ["enc files"] = { "", ".enc" }, ["type1 fonts"] = { "", ".pfb" },
  ["opentype fonts"] = { "", ".otf", ".ttf" }, ["truetype fonts"] = { "", ".ttf", ".ttc" },
}

callback.register("find_read_file", function(_, name) return find(name, kinds.tex) end)
for event, kind in pairs {
  find_font_file = "tfm", find_vf_file = "vf", find_map_file = "map", find_enc_file = "enc files",
  find_type1_file = "type1 fonts", find_truetype_file = "truetype fonts", find_opentype_file = "opentype fonts",
} do
  callback.register(event, finder(table.unpack(kinds[kind])))
end
for _, event in ipairs { "find_data_file", "find_image_file", "find_cidmap_file" } do
  callback.register(event, finder(""))
end

-- Lua code asks through the kpse library and through `require`.
local kpse_find = kpse.find_file
function kpse.find_file(name, kind, ...)
  if kind == "cnf" then return kpse_find(name, kind, ...) end
  return find(name, type(kind) == "string" and kinds[kind] or kinds.tex)
end
function kpse.lookup(name, options)
  return find(name, kinds[options and options.format] or kinds.tex)
end

table.insert(package.searchers, 2, function(name)
  local path = name:find("%.lua$") and find(name, { "" })
    or find(name, { ".lua" })
    or name:find("%.") and find((name:gsub("%.", "/")), { ".lua" })
  if path then return assert(loadfile(path)), path end
end)

-- OpenType fonts need luaotfload, which starts with LaTeX and then looks at
-- every paragraph. A document for pdfLaTeX has no use for it.
if os.getenv("LTX_DIALECT") == "pdflatex" then
  package.preload["luaotfload-main"] = function()
    luaotfload = { main = function() end }
    return luaotfload
  end
end
