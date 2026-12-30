#!/usr/bin/env python3
"""Translate Knuth's TeX and Metafont from WEB to Rust.

    translate.py OUT.rs tex.web [CHANGES.ch ...]

TeX is published as a WEB file: Pascal in pieces, woven into an explanation. This
reads the pieces, puts them together, and writes the same program in Rust. Every
Pascal global becomes a field of one struct, so that a running TeX is a value: it
can be copied, kept and resumed, which the original could not.

The master files are never edited. Changes come from change files, as they always
have, and from the few system-dependent modules replaced in REPLACED below.
"""
import re, sys

# --- System-dependent parts, which the WEB file asks each implementation to supply

# Procedures written by hand in host.rs.
HOST = {
    "a_open_in", "a_open_out", "b_open_in", "b_open_out", "w_open_in", "w_open_out", "a_close", "b_close",
    "w_close", "input_ln", "write_dvi",
}
HOST_CALLS = {"load_strings": "unit", "ltx_if": "bool", "ltx_found_name": "int", "ltx_shortfall": "int",
              "ltx_right_margin": "int", "ltx_left_margin": "int", "ltx_spacing": "bool", "ltx_forgives": "bool",
              "ltx_kerning": "bool", "ltx_pixel": "int", "ltx_kern_ligature": "int", "ltx_kern_between": "int"} | {
    # The pdfTeX primitives, in primitives.rs.
    "ltx_" + name: "unit"
    for name in "convert date extension font_int immediate last_item out_node primitives print scan_file_name "
    "set_font_int show_node ship_page begin_page line finish begin_lines "
    "begin_pass spread expand print_spread tag same_tag new_level tag_line before_context error name_job look_at_clock "
    "end_lines print_job adjust_space copy_font".split()
}

REPLACED = {
    "Read the other strings from the \\.{TEX.POOL} file and return |true|, or give an error message and return |false|":
        "load_strings; get_strings_started:=true;",
}

# Conditional sections. Statistics and INITEX are always available.
KEPT = {"init", "tini", "stat", "tats"}
DROPPED = {"debug": "gubed"}

# Constants of the original that are chosen when TeX starts. The same program can
# then take Knuth's torture test, which wants a tiny memory, and typeset a book.
SIZES = """mem_min mem_bot mem_top mem_max buf_size error_line half_error_line max_print_line stack_size
max_in_open font_max font_mem_size param_size nest_size max_strings string_vacancies pool_size save_size
trie_size trie_op_size dvi_buf_size expand_depth hyph_size""".split()

KEYWORDS = set("""as box break const continue crate dyn else enum extern false final fn for if impl in let loop
macro match mod move mut override priv pub ref return self static struct super trait true try type typeof unsafe
unsized use virtual where while yield abstract async await become do gen""".split())


# What differs for Metafont, which is only wanted to draw fonts: its base files are not
# kept, and nobody watches it draw.
METAFONT = {
    "HOST": HOST - {"write_dvi"} | {"write_gf", "load_base_file", "open_base_file", "store_base_file", "paint_row"},
    "HOST_CALLS": {"load_strings": "unit"},
    "REPLACED": {
        "Read the other strings from the \\.{MF.POOL} file and return |true|, or give an error message and return |false|":
            "load_strings; get_strings_started:=true;",
    },
    "SIZES": [],
    "USED": {},
}


def fail(message):
    sys.exit("translate.py: " + message)


# --- Change files

def merge(master, changes):
    """Apply a change file: @x old lines @y new lines @z, in order."""
    out, at = [], 0
    lines = changes.split("\n")
    i = 0
    while i < len(lines):
        if not lines[i].startswith("@x"):
            i += 1
            continue
        old, new = [], []
        i += 1
        while not lines[i].startswith("@y"):
            old.append(lines[i].rstrip())
            i += 1
        i += 1
        while not lines[i].startswith("@z"):
            new.append(lines[i].rstrip())
            i += 1
        while old and not old[0]:
            old.pop(0)
        start = at
        while at < len(master) and [l.rstrip() for l in master[at:at + len(old)]] != old:
            at += 1
        if at >= len(master):
            fail(f"a change does not match after line {start}: {old[0]!r}")
        out += master[start:at] + new
        at += len(old)
    return out + master[at:]


# --- WEB: tokens, macros and modules

TOKEN = re.compile(r"""
    (?P<skip>\s+|@[!?,/|\#+;\\&]|@[\^.:t](?:[^@]|@@)*@>)
  | (?P<comment>\{)
  | (?P<module>@<(?:[^@]|@[^>])*@>=?)
  | (?P<octal>@'[0-7]+) | (?P<hex>@"[0-9A-F]+)
  | (?P<verbatim>@=(?:[^@]|@@)*@>)
  | (?P<checksum>@\$)
  | (?P<open>@\{) | (?P<close>@\})
  | (?P<real>\d+\.\d+) | (?P<num>\d+)
  | (?P<id>[A-Za-z][A-Za-z0-9_]*)
  | (?P<pool>"(?:[^"]|"")*") | (?P<text>'(?:[^']|'')*')
  | (?P<op>:=|<>|<=|>=|==|\.\.|[-+*/=<>()\[\].,:;^\#$])
""", re.X)


class Joined(str):
    """A word put together with @&, which macros must leave alone."""


def tokenize(source):
    tokens, at = [], 0
    joined = False
    while at < len(source):
        m = TOKEN.match(source, at)
        if not m:
            fail(f"cannot read {source[at:at + 60]!r}")
        kind, text = m.lastgroup, m.group()
        at = m.end()
        if kind == "comment":
            depth = 1
            while depth:
                c = source[at]
                if c == "\\" or c == "@":
                    at += 1
                depth += (c == "{") - (c == "}")
                at += 1
            continue
        if kind == "skip":
            joined = text == "@&"
            continue
        if kind == "id":
            text = text.lower()
            if joined and tokens and tokens[-1][0] == "id":
                tokens[-1] = ("id", Joined(tokens[-1][1] + text))
                continue
        elif kind == "octal":
            kind, text = "num", int(text[2:], 8)
        elif kind == "hex":
            kind, text = "num", int(text[2:], 16)
        elif kind == "num":
            text = int(text)
        elif kind == "pool":
            text = text[1:-1].replace('""', '"').replace("@@", "@")
        elif kind == "text":
            text = text[1:-1].replace("''", "'").replace("@@", "@")
        elif kind == "verbatim":
            kind, text = "op", text[2:-2]
        joined = False
        tokens.append((kind, text))
    return tokens


class Web:
    def __init__(self, lines):
        self.macros = {}      # name -> (takes a parameter, tokens)
        self.constants = {}   # name -> tokens, in order
        self.modules = {}     # full name -> tokens
        self.program = []
        self.pool = []        # strings, in order of appearance
        self.pool_index = {}
        text = "\n".join(lines)
        text = text[re.search(r"^@\*", text, re.M).start():]
        self.parts = re.split(r"^(?=@[ *\n])", text, flags=re.M)
        self.names = sorted({self.clean(n) for n in re.findall(r"@<((?:[^@]|@[^>])*?)@>", text)} - {""})
        for part in self.parts:
            self.read(part)
        for name, body in REPLACED.items():
            self.modules[self.full(name)] = tokenize(body)

    @staticmethod
    def clean(name):
        return " ".join(name.split())

    def full(self, name):
        name = self.clean(name)
        if not name.endswith("..."):
            return name
        found = [n for n in self.names if n.startswith(name[:-3]) and not n.endswith("...")]
        if len(found) != 1:
            fail(f"module name {name!r} matches {found}")
        return found[0]

    def read(self, part):
        """One module: words, then definitions, then a piece of program."""
        # Definitions begin at the start of a line; |...| in the words can hold @d.
        start = re.search(r"^@(?:[dfDpP]|<(?:[^@]|@[^>])*@>=)|^@ *@<(?:[^@]|@[^>])*@>=|(?<=\s)@[pd](?=\s)|(?<=@ )@[pd]\b|@<(?:[^@]|@[^>])*@>=", part, re.M)
        if not start:
            return
        rest = part[start.start():]
        rest = re.sub(r"^@ (?=@<)", "", rest)
        pieces = re.split(r"(@[dfpDP]\b|@<(?:[^@]|@[^>])*@>=)", rest)
        for kind, text in tokenize("".join(p for i, p in enumerate(pieces) if i % 2 == 0)):
            if kind == "pool":
                self.intern(text)  # numbered as Tangle numbers them, used or not
        i = 1
        while i < len(pieces):
            mark, body = pieces[i], pieces[i + 1]
            if mark in ("@d", "@D"):
                self.define(tokenize(body))
            elif mark in ("@p", "@P") or mark.startswith("@<"):
                tokens = tokenize("".join(pieces[i + 1:]))
                if mark.startswith("@<"):
                    self.modules.setdefault(self.full(mark[2:-3]), []).extend(tokens)
                else:
                    self.program += tokens
                return
            i += 2

    def define(self, tokens):
        name = tokens[0][1]
        if tokens[1] == ("op", "="):
            self.constants[name] = tokens[2:]
        elif tokens[1] == ("op", "=="):
            self.macros[name] = (False, tokens[2:])
        elif tokens[1:5] == [("op", "("), ("op", "#"), ("op", ")"), ("op", "==")]:
            self.macros[name] = (True, tokens[5:])
        else:
            fail(f"odd definition of {name}")

    def intern(self, text):
        if len(text) == 1:
            return ord(text)
        if text not in self.pool_index:
            self.pool_index[text] = 256 + len(self.pool)
            self.pool.append(text)
        return self.pool_index[text]

    def expand(self):
        """The whole program as Pascal tokens."""
        out = []
        stack = [iter(self.program)]
        pending = []
        meta = 0

        def pull():
            if pending:
                return pending.pop()
            while stack:
                token = next(stack[-1], None)
                if token is not None:
                    return token
                stack.pop()
            return None

        while (token := pull()) is not None:
            kind, text = token
            if kind == "id" and text in DROPPED and not meta:
                depth = 1
                while depth:
                    t = pull()
                    depth += (t == ("id", text)) - (t == ("id", DROPPED[text]))
                continue
            if kind == "open":
                meta += 1
            elif kind == "close":
                meta -= 1
            elif meta:
                continue
            elif kind == "module":
                name = self.full(text[2:-2])
                if name not in self.modules:
                    fail(f"no module {name!r}")
                pending.extend(reversed(self.modules[name]))
            elif kind == "id" and text in KEPT:
                continue
            elif kind == "id" and text in self.macros and text not in SIZES and not isinstance(text, Joined):
                takes, body = self.macros[text]
                if takes:
                    if pull() != ("op", "("):
                        fail(f"{text} needs a parameter")
                    argument, depth = [], 1
                    while True:
                        t = pull()
                        depth += (t in (("op", "("), ("op", "["))) - (t in (("op", ")"), ("op", "]")))
                        if not depth:
                            break
                        argument.append(t)
                    whole = []
                    for t in body:
                        whole.extend(argument if t == ("op", "#") else [t])
                    body = whole
                pending.extend(reversed(body))
            elif kind == "pool":
                out.append(("num", self.intern(text)))
            elif kind == "checksum":
                out.append(("num", 0))
            elif kind == "num" and len(out) > 1 and out[-1] == ("op", ".") and out[-2][0] == "num":
                out[-2:] = [("real", f"{out[-2][1]}.{text}")]  # float_constant(0) is 0.0
            else:
                out.append(token)
        return out


# --- Pascal

class Parser:
    """Recursive descent over the Pascal that TeX uses. Nodes are tuples."""

    def __init__(self, tokens, web):
        self.t, self.i, self.web = tokens, 0, web

    def peek(self, ahead=0):
        return self.t[self.i + ahead] if self.i + ahead < len(self.t) else ("end", "")

    def next(self):
        self.i += 1
        return self.t[self.i - 1]

    def at(self, text):
        kind, value = self.peek()
        return kind in ("id", "op") and value == text

    def take(self, text):
        if self.at(text):
            self.i += 1
            return True
        return False

    def need(self, text):
        if not self.take(text):
            fail(f"expected {text!r} at {[v for _, v in self.t[self.i - 14:self.i + 8]]}")

    def name(self):
        kind, value = self.next()
        if kind != "id":
            fail(f"expected a name at {[v for _, v in self.t[self.i - 14:self.i + 8]]}")
        return value

    # Declarations

    def whole(self):
        self.need("program"); self.name(); self.need(";")
        block = self.block()
        self.need(".")
        return block

    def block(self):
        block = {"labels": [], "consts": [], "types": [], "vars": [], "routines": [], "body": None}
        while not self.at("begin"):
            while self.take(";"):
                pass
            if self.take("label"):
                while not self.take(";"):
                    self.next()
            elif self.take("const"):
                while self.peek()[0] == "id" and self.peek(1) == ("op", "="):
                    name = self.name(); self.next()
                    block["consts"].append((name, self.expression())); self.need(";")
            elif self.take("type"):
                while self.peek()[0] == "id" and self.peek(1) == ("op", "="):
                    name = self.name(); self.next()
                    block["types"].append((name, self.type())); self.need(";")
            elif self.take("var"):
                self.variables(block["vars"])
            elif self.at("procedure") or self.at("function"):
                block["routines"].append(self.routine())
            else:
                fail(f"odd declaration at {[v for _, v in self.t[self.i - 14:self.i + 8]]}")
        block["body"] = self.statement()
        return block

    def variables(self, into):
        while self.peek()[0] == "id" and self.peek(1)[1] in (",", ":"):
            names = [self.name()]
            while self.take(","):
                names.append(self.name())
            self.need(":")
            kind = self.type()
            into.extend((n, kind) for n in names)
            while self.take(";"):
                pass

    def type(self):
        self.take("packed")
        if self.take("array"):
            self.need("["); index = self.type(); self.need("]"); self.need("of")
            return ("array", index, self.type())
        if self.take("file"):
            self.need("of")
            return ("file", self.type())
        if self.take("record"):
            fields, depth = [], 1
            start = self.i
            while depth:
                t = self.next()
                depth += (t == ("id", "record")) - (t == ("id", "end"))
            end, self.i = self.i, start
            if ("id", "case") not in self.t[start:end]:
                while self.peek()[0] == "id" and not self.at("end"):
                    self.variables(fields)
            self.i = end
            return ("record", fields)
        low = self.simple()
        if self.take(".."):
            return ("range", low, self.simple())
        if low[0] == "name":
            return ("named", low[1])
        fail(f"odd type {low}")

    def routine(self):
        function = self.next()[1] == "function"
        name = self.name()
        params = []
        if self.take("("):
            while not self.take(")"):
                by_reference = self.take("var")
                group = []
                names = [self.name()]
                while self.take(","):
                    names.append(self.name())
                self.need(":")
                kind = self.type()
                params.extend((n, kind, by_reference) for n in names)
                self.take(";")
        result = None
        if function and self.take(":"):
            result = self.type()
        self.need(";")
        if self.take("forward"):
            self.need(";")
            return {"name": name, "forward": True, "params": params, "result": result}
        block = self.block()
        self.need(";")
        return {"name": name, "forward": False, "params": params, "result": result, **block}

    # Statements

    def label(self):
        """A constant followed by a colon."""
        i, depth = self.i, 0
        while True:
            kind, value = self.t[i]
            if (kind, value) == ("op", ":"):
                break
            if not (kind == "num" or (kind == "id" and value in self.web.constants) or value in ("+", "-")):
                return None
            i += 1
        if i == self.i:
            return None
        names = [str(v) for _, v in self.t[self.i:i]]
        value = self.web_value(self.t[self.i:i])
        self.i = i + 1
        return value, "_".join(n for n in names if n not in "+-")

    def web_value(self, tokens):
        return value_of(Parser(list(tokens) + [("op", ";")], self.web).expression(), self.web)

    def sequence(self, *ends):
        """Statements up to one of `ends`: a list of (labels, statement)."""
        items = []
        while True:
            labels = []
            while (label := self.label()) is not None:
                labels.append(label)
            if any(self.at(e) for e in ends):
                if labels:
                    items.append((labels, ("empty",)))
                return ("sequence", items)
            items.append((labels, self.statement()))
            if not any(self.at(e) for e in ends):
                self.need(";")

    def statement(self):
        label = self.label()
        if label:
            return ("sequence", [([label], self.statement())])
        if self.take("begin"):
            body = self.sequence("end")
            self.need("end")
            return body
        if self.take("if"):
            test = self.expression(); self.need("then")
            yes = self.statement()
            return ("if", test, yes, self.statement() if self.take("else") else None)
        if self.take("while"):
            test = self.expression(); self.need("do")
            return ("while", test, self.statement())
        if self.take("repeat"):
            body = self.sequence("until"); self.need("until")
            return ("repeat", body, self.expression())
        if self.take("for"):
            var = self.name(); self.need(":=")
            low = self.expression()
            down = self.take("downto")
            down or self.need("to")
            high = self.expression(); self.need("do")
            return ("for", var, low, high, down, self.statement())
        if self.take("goto"):
            tokens = []
            while self.peek()[0] == "num" or self.peek()[1] in self.web.constants or self.peek()[1] in ("+", "-"):
                tokens.append(self.next())
            return ("goto", self.web_value(tokens), str(tokens[0][1]))
        if self.take("case"):
            return self.case()
        if self.at("end") or self.at(";") or self.at("until") or self.at("else") or self.at("others"):
            return ("empty",)
        target = self.primary()
        if self.take(":="):
            return ("assign", target, self.expression())
        return ("call", target)

    def case(self):
        subject = self.expression(); self.need("of")
        arms, default = [], None
        while not self.take("end"):
            if self.take(";"):
                continue
            if self.take("others"):
                self.need(":")
                default = self.statement()
                continue
            keys = [self.expression()]
            while self.take(","):
                keys.append(self.expression())
            self.need(":")
            arms.append((keys, self.statement()))
        return ("case", subject, arms, default)

    # Expressions

    def expression(self):
        left = self.simple()
        if self.peek()[0] == "op" and self.peek()[1] in ("=", "<>", "<", ">", "<=", ">="):
            op = self.next()[1]
            return ("binary", op, left, self.simple())
        return left

    def simple(self):
        if self.take("-"):
            left = ("negate", self.term())
        else:
            self.take("+")
            left = self.term()
        while self.peek() in (("op", "+"), ("op", "-"), ("id", "or")):
            op = self.next()[1]
            left = ("binary", op, left, self.term())
        return left

    def term(self):
        left = self.factor()
        while self.peek() in (("op", "*"), ("op", "/"), ("id", "div"), ("id", "mod"), ("id", "and")):
            op = self.next()[1]
            left = ("binary", op, left, self.factor())
        return left

    def factor(self):
        if self.take("not"):
            return ("not", self.factor())
        if self.take("-"):
            return ("negate", self.factor())
        if self.take("+"):
            return self.factor()
        kind, value = self.peek()
        if kind == "num":
            self.next()
            return ("num", value)
        if kind == "real":
            self.next()
            return ("real", value)
        if kind == "text":
            self.next()
            return ("text", value)
        if self.take("("):
            inside = self.expression(); self.need(")")
            return inside
        return self.primary()

    def primary(self):
        node = ("name", self.name())
        while True:
            if self.take("["):
                index = self.expression()
                while self.take(","):
                    fail("two subscripts")
                self.need("]")
                node = ("index", node, index)
            elif self.take("."):
                node = ("field", node, self.name())
            elif self.take("^"):
                node = ("peek", node)
            elif self.take("("):
                args = []
                while not self.take(")"):
                    arg = self.expression()
                    if self.take(":"):
                        width = self.expression()
                        arg = ("width", arg, width)
                    args.append(arg)
                    self.take(",")
                node = ("apply", node, args)
            else:
                return node


def value_of(node, web):
    """The value of a constant expression."""
    kind = node[0]
    if kind == "num":
        return node[1]
    if kind == "text" and len(node[1]) == 1:
        return ord(node[1])
    if kind == "name":
        if node[1] in web.constants:
            return web.value(node[1])
        fail(f"{node[1]} is not constant")
    if kind == "negate":
        return -value_of(node[1], web)
    if kind == "binary":
        a, b = value_of(node[2], web), value_of(node[3], web)
        return {"+": lambda: a + b, "-": lambda: a - b, "*": lambda: a * b, "div": lambda: int(a / b), "mod": lambda: a % b}[node[1]]()
    fail(f"not constant: {node}")


def constant_value(web, name, cache={}):
    if name not in cache:
        cache[name] = value_of(web.constant_node(name), web)
    return cache[name]


Web.value = constant_value


def constant_node(web, name):
    """A numeric macro, or a Pascal constant once the program is parsed."""
    tokens = web.constants[name]
    if isinstance(tokens, tuple):
        return tokens
    expanded = []
    for kind, value in tokens:
        if kind == "pool":
            expanded.append(("num", web.intern(value)))
        elif kind == "id" and value in web.macros:
            expanded += web.macros[value][1]
        else:
            expanded.append((kind, value))
    return Parser(expanded + [("op", ";")], web).expression()


Web.constant_node = constant_node

# --- Rust

INT, BOOL, REAL, CHAR, WORD, TEXT, UNIT = "int", "bool", "real", "char", "word", "text", "unit"
RUST = {INT: "i32", BOOL: "bool", REAL: "f64", CHAR: "u8", WORD: "Word"}
BUILTIN = {"integer": INT, "boolean": BOOL, "real": REAL, "char": CHAR, "text_char": CHAR, "glue_ratio": REAL}
BYTES = ["packed_ascii_code", "ascii_code", "eight_bits"]
# How much of each large array is in use, for checkpoints. Memory has two parts in use,
# at both ends; what only INITEX needs is never kept.
FONT_TABLES = """font_check font_size font_dsize font_params font_name font_area font_bc font_ec font_glue hyphen_char
skew_char bchar_label font_bchar font_false_bchar char_base width_base height_base depth_base italic_base lig_kern_base
kern_base exten_base param_base""".split()
USED = {
    "buffer": "self.first.max(self.cur_input.limit_field + 1) + 1", "str_pool": "self.pool_ptr", "str_start": "self.str_ptr + 1",
    "mem": "self.lo_mem_max + 1", "save_stack": "self.save_ptr + 1", "input_stack": "self.input_ptr + 1",
    "param_stack": "self.param_ptr + 1", "nest": "self.nest_ptr + 1", "font_info": "self.fmem_ptr", "dvi_buf": "self.dvi_ptr",
    "trie": "self.trie_max + 1", "hyf_distance": "self.trie_op_ptr", "hyf_num": "self.trie_op_ptr", "hyf_next": "self.trie_op_ptr",
} | {t: "self.font_ptr + 1" for t in FONT_TABLES} | {
    t: "0" for t in "trie_op_hash trie_op_lang trie_op_val trie_c trie_o trie_l trie_r trie_hash trie_taken".split()}
WORDS = {"memory_word", "two_halves", "four_quarters"}
FILES = {"term_out", "log_file", "write_file"}


def rename(name):
    return name + "_" if name in KEYWORDS else name


class Rust:
    def __init__(self, web, block):
        self.web, self.block = web, block
        self.types = dict(block["types"])
        self.globals = {n: self.kind(t) for n, t in block["vars"]}
        self.global_types = dict(block["vars"])
        self.routines = {}
        for r in block["routines"]:
            if r["name"] not in self.routines or not r["forward"]:
                old = self.routines.get(r["name"])
                if old and not r["params"]:
                    r["params"], r["result"] = old["params"], r["result"] or old["result"]
                self.routines[r["name"]] = r
        self.locals, self.result, self.fresh = {}, None, 0
        self.owner = "self."
        self.out = []

    # Types

    def kind(self, t):
        if t[0] == "range":
            return INT
        if t[0] == "named":
            name = t[1]
            if name in BUILTIN:
                return BUILTIN[name]
            if name in WORDS:
                return WORD
            if name in ("alpha_file", "byte_file", "word_file"):
                return ("file", name)
            if self.types[name][0] == "record":
                return ("record", name)
            return self.kind(self.types[name])
        if t[0] == "array":
            low = t[1]
            while low[0] == "named":
                low = self.types.get(low[1], ("range", ("num", 0), ("num", 255)))  # char
            # Memory may begin above 0; start its array at 0 all the same, and never subtract.
            first = ("num", 0) if low[1] == ("name", "mem_min") else low[1]
            # Codes that fit in a byte take a byte.
            element = CHAR if t[2] in [("named", n) for n in BYTES] else self.kind(t[2])
            return ("array", first, low[2], element)
        if t[0] == "file":
            return ("file", None)
        fail(f"odd type {t}")

    def rust_type(self, kind):
        if kind in RUST:
            return RUST[kind]
        if kind[0] == "array":
            return f"Vec<{self.rust_type(kind[3])}>"
        if kind[0] == "record":
            return "".join(w.capitalize() for w in kind[1].split("_"))
        if kind[0] == "file":
            return "File"
        fail(f"no Rust type for {kind}")

    def zero(self, kind):
        if kind[0] == "array" and kind not in RUST:
            low, high = self.const(kind[1]), self.const(kind[2])
            size = f"({high}) - ({low}) + 1"
            return f"zeros::<{self.rust_type(kind[3])}>({size})" if kind[3] in RUST else f"(0..{size}).map(|_| {self.zero(kind[3])}).collect()"
        return "Default::default()"

    def const(self, node):
        return self.expr(node)[0]

    def sized(self, node):
        """Whether a constant depends on a size chosen when TeX starts."""
        if not isinstance(node, tuple):
            return False
        if node[0] == "name":
            return node[1] in SIZES or node[1] in self.web.constants and self.sized(self.web.constant_node(node[1]))
        return any(self.sized(n) for n in node[1:])

    # Expressions: each gives (code, kind)

    def temp(self):
        self.fresh += 1
        return f"t{self.fresh}"

    def calls(self, node):
        """Whether evaluating this can change the state."""
        if not isinstance(node, tuple):
            return any(self.calls(n) for n in node) if isinstance(node, list) else False
        if node[0] == "name":
            return node[1] not in self.locals and (node[1] in self.routines or node[1] in HOST_CALLS)
        return any(self.calls(n) for n in node[1:] if isinstance(n, (tuple, list)))

    def reads(self, node):
        """Whether evaluating this looks at the state at all."""
        if not isinstance(node, tuple):
            return any(self.reads(n) for n in node) if isinstance(node, list) else False
        if node[0] == "name":
            return node[1] in self.globals or node[1] in self.routines
        return any(self.reads(n) for n in node[1:] if isinstance(n, (tuple, list)))

    def expr(self, node):
        kind = node[0]
        if kind == "num":
            return str(node[1]), INT
        if kind == "real":
            return node[1], REAL
        if kind == "text":
            return (str(ord(node[1])), CHAR) if len(node[1]) == 1 else (rust_string(node[1]), TEXT)
        if kind == "not":
            return f"!{self.atom(node[1])}", BOOL
        if kind == "negate":
            code, k = self.expr(node[1])
            return f"-{self.wrap(node[1], code)}", k
        if kind == "binary":
            return self.binary(node)
        if kind == "name":
            return self.named(node[1])
        if kind == "index":
            return self.index(node)
        if kind == "field":
            return self.field(node)
        if kind == "apply":
            return self.apply(node[1][1], node[2])
        if kind == "peek":
            name, _ = self.expr(node[1])
            return (f"{name}.now()", WORD) if "fmt_file" in name or "base_file" in name else (f"{name}.byte()", INT)
        fail(f"odd expression {node}")

    def wrap(self, node, code):
        return code if node[0] in ("num", "name", "index", "field", "apply", "real", "text", "peek") else f"({code})"

    def atom(self, node):
        return self.wrap(node, self.expr(node)[0])

    def binary(self, node):
        _, op, a, b = node
        (left, ka), (right, kb) = self.expr(a), self.expr(b)
        left, right = self.wrap(a, left), self.wrap(b, right)
        if op in ("and", "or"):
            return f"{left} {'&&' if op == 'and' else '||'} {right}", BOOL
        if op == "/" or REAL in (ka, kb):
            left = left if ka == REAL else f"f64::from({self.bare(left)})"
            right = right if kb == REAL else f"f64::from({self.bare(right)})"
            ka = kb = REAL
        elif CHAR in (ka, kb) and (ka != kb or op in "+-*divmod"):
            left = f"i32::from({left})" if ka == CHAR and a[0] != "text" else left
            right = f"i32::from({right})" if kb == CHAR and b[0] != "text" else right
            ka = INT
        if op in ("=", "<>", "<", ">", "<=", ">="):
            # `a as i32 < b` would not parse; nothing here ends in a cast.
            return f"{left} {({'=': '==', '<>': '!='}).get(op, op)} {right}", BOOL
        return f"{left} {({'div': '/', 'mod': '%'}).get(op, op)} {right}", ka

    @staticmethod
    def bare(code):
        return code[1:-1] if code.startswith("(") and code.endswith(")") and code.count("(") == 1 else code

    def named(self, name):
        if name in self.locals:
            return rename(name), self.locals[name]
        if name in self.globals:
            if self.globals[name][0] == "file":
                return f"self.host.{name}", self.globals[name]
            return f"{self.owner}{rename(name)}", self.globals[name]
        if name in ("true", "false"):
            return name, BOOL
        if name in SIZES:
            return f"{self.owner}size.{name}", INT
        if name in self.web.constants:
            if self.sized(self.web.constant_node(name)):
                return f"({self.const(self.web.constant_node(name))})", INT
            return name.upper(), INT
        if name in self.routines or name in HOST_CALLS:
            return self.apply(name, [])
        fail(f"unknown name {name}")

    def subscript(self, node, low):
        """An index as usize, counted from the array's first element."""
        base = value_of(low, self.web) if low[0] == "num" else None
        code, k = self.expr(node)
        if base and node[0] == "num":
            return str(node[1] - base)
        if k == CHAR:
            return f"usize::from({code})" if base == 0 else f"usize::from({code}) - {self.const(low)}"
        if base == 0:
            return str(node[1]) if node[0] == "num" else f"{self.wrap(node, code)} as usize"
        return f"({code} - {self.atom(low)}) as usize"

    def index(self, node):
        array, k = self.expr(node[1])
        if self.calls(node[2]):
            name = self.temp()
            return f"{{ let {name} = {self.subscript(node[2], k[1])}; {array}[{name}] }}", k[3]
        return f"{array}[{self.subscript(node[2], k[1])}]", k[3]

    def field(self, node):
        base, field = node[1], node[2]
        code, k = self.expr(base)
        if k == WORD:
            if field in ("hh", "qqqq"):
                return code, WORD
            return f"{code}.{'int' if field == 'sc' else field}()", REAL if field == "gr" else INT
        fields = dict(self.types[k[1]][1])
        return f"{code}.{rename(field)}", self.kind(fields[field])

    def apply(self, name, args):
        if name in ("ord", "chr"):
            code, k = self.expr(args[0])
            if name == "chr":
                return f"({code}) as u8", CHAR
            return f"i32::from({code})", INT
        if name == "abs":
            code, k = self.expr(args[0])
            return f"{self.wrap(args[0], code)}.abs()", k
        if name == "odd":
            return f"({self.atom(args[0])} & 1 != 0)", BOOL
        if name in ("round", "trunc"):
            code, _ = self.expr(args[0])
            return f"{name}({code})", INT
        if name == "eof":
            return f"{self.expr(args[0])[0]}.eof()", BOOL
        routine = self.routines.get(name)
        if routine and not routine["forward"] or name in HOST_CALLS:
            result = self.kind(routine["result"]) if routine and routine["result"] else HOST_CALLS.get(name, UNIT)
            params = [self.kind(p[1]) for p in routine["params"]] if routine else []
            codes = []
            for i, arg in enumerate(args):
                if i < len(params) and isinstance(params[i], tuple) and params[i][0] == "file":
                    codes.append(self.file(arg))
                    continue
                code, k = self.expr(arg)
                if i < len(params):
                    code = self.coerce(code, k, params[i])
                codes.append(code)
            if any(self.calls(a) for a in args):
                names = [self.temp() for _ in codes]
                lets = "".join(f"let {n} = {c}; " for n, c in zip(names, codes))
                return f"{{ {lets}self.{rename(name)}({', '.join(names)}) }}", result
            return f"self.{rename(name)}({', '.join(codes)})", result
        fail(f"unknown routine {name}")

    def file(self, node):
        """Files are passed by naming them."""
        if node[0] == "index":
            return f"Stream::{camel(node[1][1])}({self.expr(node[2])[0]})"
        return f"Stream::{camel(node[1])}"

    # Statements

    def emit(self, line):
        self.out.append(line)

    def assign(self, target, value):
        code, k = self.expr(value) if value[0] != "ready" else value[1:]
        # A function's name on the left is its result.
        if target[0] == "name" and target[1] == self.result:
            return self.emit(f"result = {self.coerce(code, k, self.locals['result'])};")
        if target[0] == "peek":
            name, _ = self.expr(target[1])
            return self.emit(f"{name}.set({code});")
        if target[0] == "field":
            base, bk = self.expr(target[1])
            if bk == WORD and target[2] not in ("hh", "qqqq"):
                setter = "set_int" if target[2] in ("int", "sc") else f"set_{target[2]}"
                code = self.coerce(code, k, REAL if target[2] == "gr" else INT)
                return self.store(target[1], lambda place: f"{place}.{setter}(", code, ")", value)
        _, tk = self.expr(target)
        return self.store(target, lambda place: f"{'*' * place.endswith('.word()')}{place} = ", self.coerce(code, k, tk), "", value)

    def coerce(self, code, have, want):
        if have == TEXT:
            return f"b{code}.to_vec()"
        if have == INT and want == REAL:
            return f"f64::from({code})"
        if have == CHAR and want == INT:
            return code if code.isdigit() else f"i32::from({code})"
        if have == INT and want == CHAR:
            return f"({code}) as u8"
        return code

    def store(self, target, before, code, after, value):
        """Write to a place, working out where before borrowing it."""
        place, indexes = self.place(target)
        if indexes and (self.reads_any(target) or self.reads(value) or value[0] == "ready"):
            for name, index in indexes:
                self.emit(f"let {name} = {index};")
            if not re.fullmatch(r"-?\w+", code):
                name = self.temp()
                self.emit(f"let {name} = {code};")
                code = name
        else:
            for name, index in indexes:
                place = place.replace(f"[{name}]", f"[{index}]")
        self.emit(f"{before(place)}{code}{after};")

    def reads_any(self, target):
        while target[0] in ("index", "field"):
            if target[0] == "index" and self.reads(target[2]):
                return True
            target = target[1]
        return False

    def place(self, node):
        if node[0] == "index":
            inner, indexes = self.place(node[1])
            _, k = self.expr(node[1])
            name = self.temp()
            return f"{inner}[{name}]", indexes + [(name, self.subscript(node[2], k[1]))]
        if node[0] == "field":
            inner, indexes = self.place(node[1])
            _, k = self.expr(node[1])
            return (inner if k == WORD else f"{inner}.{rename(node[2])}"), indexes
        return self.expr(node)[0].replace(".now()", ".word()"), []

    def write(self, name, args):
        stream = self.file(args[0])
        for arg in args[1:]:
            if arg[0] == "width":
                arg = arg[1]  # TeX only ever asks for a width of 1
            code, k = self.expr(arg)
            if self.globals.get(args[0][1]) == ("file", "byte_file"):
                self.emit(f"self.write_byte({stream}, ({code}) as u8);")
                continue
            self.emit({TEXT: f"self.write_text({stream}, {code});", CHAR: f"self.write_byte({stream}, {code});"}.get(k, f"self.write_int({stream}, {code});"))
        if name == "write_ln":
            self.emit(f"self.write_byte({stream}, b'\\n');")

    def body(self, node, env):
        """A statement in braces."""
        self.emit("{")
        self.statement(node, env)
        self.emit("}")

    def statement(self, node, env):
        kind = node[0]
        if kind == "empty":
            return
        if kind == "sequence":
            return self.sequence(node[1], env)
        if kind == "assign":
            if self.calls(node[2]) and node[1][0] != "name":
                # Pascal reads the right side with the state it finds.
                code, k = self.expr(node[2])
                name = self.temp()
                self.emit(f"let {name} = {code};")
                return self.assign(node[1], ("ready", name, k))
            return self.assign(node[1], node[2])
        if kind == "call":
            target = node[1]
            name, args = (target[1], []) if target[0] == "name" else (target[1][1], target[2])
            if name in ("write", "write_ln"):
                return self.write(name, args)
            if name in ("get", "put"):
                return self.emit(f"{self.expr(args[0])[0]}.{name}();")
            if name in ("reset", "rewrite"):
                return  # only the terminal, which the host has open already
            if name in ("break", "break_in"):
                return self.emit("self.flush_terminal();") if name == "break" else None
            return self.emit(self.apply(name, args)[0] + ";")
        if kind == "if":
            self.emit(f"if {self.expr(node[1])[0]} {{")
            self.statement(node[2], env)
            if node[3] and node[3] != ("empty",):
                self.emit("} else {")
                self.statement(node[3], env)
            return self.emit("}")
        if kind == "while":
            forever = node[1] == ("name", "true")
            self.emit("loop {" if forever else f"while {self.expr(node[1])[0]} {{")
            self.statement(node[2], env)
            return self.emit("}")
        if kind == "repeat":
            self.emit("loop {")
            self.statement(node[1], env)
            return self.emit(f"if {self.expr(node[2])[0]} {{ break; }} }}")
        if kind == "for":
            _, var, low, high, down, inner = node
            code, k = self.named(var)
            counter = self.temp()
            low, high = self.expr(low)[0], self.expr(high)[0]
            span = f"({high}..={low}).rev()" if down else f"{low}..={high}"
            self.emit(f"for {counter} in {span} {{ {code} = {self.coerce(counter, INT, k)};")
            self.statement(inner, env)
            return self.emit("}")
        if kind == "goto":
            if node[1] in env:
                return self.emit(env[node[1]] + ";")
            return self.emit(f"self.leave(); // to {node[2]}")
        if kind == "case":
            self.emit(f"match {self.expr(node[1])[0]} {{")
            for keys, inner in node[2]:
                values = [value_of(k, self.web) for k in keys]
                self.emit(" | ".join(map(str, values)) + f" => {{ // {', '.join(describe(k) for k in keys)}")
                self.statement(inner, env)
                self.emit("}")
            self.emit("_ => {")
            if node[3]:
                self.statement(node[3], env)
            self.emit("}")
            return self.emit("}")
        fail(f"odd statement {node}")

    # Labels and goto
    #
    # A jump backwards re-enters a loop; a jump forwards leaves a block. For each
    # list of statements that holds labels, find the span that each jump needs,
    # make the spans nest, and give each its own loop or block.

    def sequence(self, items, env):
        labels = {number: (i, name) for i, (names, _) in enumerate(items) for number, name in names}
        if not labels:
            for _, statement in items:
                self.statement(statement, env)
            return
        targets = [jumps(statement) for _, statement in items]
        spans = []  # [first, last, is a loop, label]
        for number, (at, name) in labels.items():
            back = [i for i, t in enumerate(targets) if number in t and i >= at]
            forth = [i for i, t in enumerate(targets) if number in t and i < at]
            if back:
                spans.append([at, max(back), True, number])
            if forth:
                spans.append([min(forth), at - 1, False, number])
        changed = True
        while changed:
            changed = False
            for a in spans:
                for b in spans:
                    if a[0] < b[0] <= a[1] < b[1]:  # they cross
                        if not b[2]:
                            b[0] = a[0]     # a block may start earlier
                        elif a[2]:
                            a[1] = b[1]     # a loop may end later
                        else:
                            return self.machine(items, labels, env)  # a jump into a loop
                        changed = True
        spans.sort(key=lambda s: (s[0], -s[1], not s[2]))
        self.fresh += 1
        tags = {(number, loop): f"'{clean_label(name)}_{'again' if loop else 'on'}{self.fresh}" for number, (_, name) in labels.items() for loop in (True, False)}

        def nest(first, last, spans):
            i = first
            while i <= last:
                span = next((s for s in spans if s[0] == i), None)
                if span:
                    rest = [s for s in spans if s is not span]
                    tag = tags[span[3], span[2]]
                    self.emit(f"{tag}: {'loop ' if span[2] else ''}{{")
                    nest(i, span[1], [s for s in rest if s[0] >= i and s[1] <= span[1]])
                    self.emit("break; }" if span[2] else "}")
                    i, spans = span[1] + 1, [s for s in rest if s[0] > span[1]]
                    continue
                inner = dict(env)
                for number, (at, _) in labels.items():
                    if i >= at:
                        inner[number] = f"continue {tags[number, True]}"
                    else:
                        inner[number] = f"break {tags[number, False]}"
                self.statement(items[i][1], inner)
                i += 1

        nest(0, len(items) - 1, spans)

    def machine(self, items, labels, env):
        """When jumps enter loops sideways: a loop over numbered states."""
        self.fresh += 1
        tag, state = f"'go{self.fresh}", f"state{self.fresh}"
        starts = sorted({0} | {at for at, _ in labels.values()})
        self.emit(f"let mut {state} = 0; {tag}: loop {{ match {state} {{")
        inner = dict(env)
        for number, (at, _) in labels.items():
            inner[number] = f"{{ {state} = {starts.index(at)}; continue {tag}; }}"
        for n, start in enumerate(starts):
            end = starts[n + 1] if n + 1 < len(starts) else len(items)
            self.emit(f"{n} => {{" if n + 1 < len(starts) else "_ => {")
            for _, statement in items[start:end]:
                self.statement(statement, inner)
            self.emit(f"{state} = {n + 1}; }}" if n + 1 < len(starts) else "break; }")
        self.emit("} }")

    # The program

    def routine(self, r):
        self.locals = {n: self.kind(t) for n, t, _ in r["params"]}
        self.result, self.fresh = None, 0
        params = "".join(f", mut {rename(n)}: {'Stream' if isinstance(self.kind(t), tuple) else self.rust_type(self.kind(t))}" for n, t, _ in r["params"])
        returns = ""
        if r["result"]:
            self.result = r["name"]
            self.locals["result"] = self.kind(r["result"])
            returns = f" -> {self.rust_type(self.locals['result'])}"
        name = rename(r["name"])
        # tokens.rs handles ordinary stored tokens and delegates everything else.
        if name == "get_next" and "gf_buf" not in self.globals:
            name = "get_next_full"
        self.emit(f"pub fn {name}(&mut self{params}){returns} {{")
        if r["result"]:
            self.emit(f"let mut result: {returns[4:]} = Default::default();")
        for n, t in r["vars"]:
            self.locals[n] = self.kind(t)
            self.emit(f"let mut {rename(n)}: {self.rust_type(self.locals[n])} = {self.zero(self.locals[n])};")
        self.statement(r["body"], {})
        self.emit("result }" if r["result"] else "}")
        self.emit("")

    def program(self):
        web = self.web
        self.emit("// Knuth's program, translated from WEB by translate.py. Do not edit: change the")
        self.emit("// change file, or the translator, and run it again.")
        self.emit("#![allow(unused_mut, unused_variables, unused_assignments, unused_labels, unused_parens, unused_braces)]")
        self.emit("#![allow(unreachable_code, dead_code, unused_comparisons, clippy::all)]")
        metafont = "gf_buf" in self.globals
        self.emit("use crate::metafont::*;\n" if metafont else "use crate::frozen::{skip, Frozen};\nuse crate::host::*;\n")
        for name in web.constants:
            node = web.constant_node(name)
            if name in SIZES or self.sized(node) or node[0] == "text" and len(node[1]) != 1:
                continue
            self.emit(f"pub const {name.upper()}: i32 = {self.expr(node)[0]};")
        self.emit("")
        for name, t in self.types.items():
            if t[0] == "record" and name not in WORDS:
                self.emit("#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]\n#[repr(C)]")
                self.emit(f"pub struct {self.rust_type(('record', name))} {{")
                for n, ft in t[1]:
                    self.emit(f"pub {rename(n)}: {self.rust_type(self.kind(ft))},")
                self.emit("}\n")
        if metafont:
            self.emit("/// A Metafont, about to draw one font.\npub struct Mf {\npub host: Desk,")
        else:
            self.emit("/// A TeX, running or at rest.\npub struct Tex {\npub host: Host,\npub extra: crate::primitives::Extra,\npub pdf: crate::pdf::Pdf,\npub look: crate::look::Look,\n/// Who takes checkpoints, if anyone does.\npub keeper: Option<Box<crate::session::Keeper>>,\npub size: Sizes,")
        is_file = lambda k: k[0] == "file" or k[0] == "array" and k[3][0] == "file"
        fields = {n: k for n, k in self.globals.items() if not is_file(k)}  # files belong to the host
        for name, kind in fields.items():
            self.emit(f"pub {rename(name)}: {self.rust_type(kind)},")
        if metafont:
            self.emit("}\n\nimpl Mf {\npub fn new(host: Desk) -> Self {\nSelf {\nhost,")
        else:
            self.emit("}\n\nimpl Tex {\npub fn new(host: Host, size: Sizes) -> Self {\nSelf {\nhost,\nextra: Default::default(),\npdf: Default::default(),\nlook: Default::default(),\nkeeper: None,")
        self.owner = ""
        for name, kind in fields.items():
            self.emit(f"{rename(name)}: {self.zero(kind)},")
        self.owner = "self."
        self.emit("}\n}\n" if metafont else "size,\n}\n}\n")
        if not metafont:
            self.checkpoints(fields)
        for r in self.routines.values():
            if r["name"] not in HOST and not r["forward"]:
                self.routine(r)
        self.locals, self.result, self.fresh = {}, None, 0
        self.emit("pub fn run(&mut self) {")
        self.statement(self.block["body"], {})
        self.emit("}\n}\n")
        self.emit("/// The strings that Tangle would have put in the pool file, from number 256.")
        self.emit("pub const POOL: &[&str] = &[")
        for text in web.pool:
            self.emit(rust_string(text) + ",")
        self.emit("];")
        return "\n".join(self.out)

    def checkpoints(self, fields):
        self.emit("/// What is in use of every table and variable, as bytes.\npub(crate) fn freeze(&self, out: &mut Vec<u8>) {")
        self.emit("self.mem[self.hi_mem_min as usize..=self.mem_end as usize].put(out);")
        arrays = [n for n, k in fields.items() if k[0] == "array" and k not in RUST]
        for name in fields:
            n = rename(name)
            self.emit(f"self.{n}[..{f'({USED[name]}) as usize' if name in USED else ''}].put(out);" if name in arrays else f"self.{n}.put(out);")
        self.emit("}\n")
        self.emit("/// Go back to that. None if these are not such bytes.\npub(crate) fn thaw(&mut self, mut from: &[u8]) -> Option<()> {\nlet from = &mut from;")
        self.emit("let high = *from;\nskip(from)?;")
        for name in fields:
            n = rename(name)
            self.emit(f"self.{n}.take_from(from)?;")
        self.emit("self.mem[self.hi_mem_min as usize..].take_from(&mut &*high)\n}\n")


def jumps(node, inside=False):
    """The labels a statement jumps to, other than those it holds itself."""
    if not isinstance(node, (tuple, list)):
        return set()
    if isinstance(node, tuple) and node and node[0] == "goto":
        return {node[1]}
    found = set().union(*(jumps(n) for n in node)) if node else set()
    if isinstance(node, tuple) and node and node[0] == "sequence":
        found -= {number for names, _ in node[1] for number, _ in names}
    return found


def describe(node):
    if node[0] == "binary":
        return f"{describe(node[2])}{node[1]}{describe(node[3])}"
    return str(node[1])


def clean_label(name):
    return re.sub(r"\W", "_", name) if not name[0].isdigit() else "l" + name


def camel(name):
    return "".join(w.capitalize() for w in name.split("_"))


def rust_string(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main():
    out, master, *changes = sys.argv[1:]
    if master.endswith("mf.web"):
        globals().update(METAFONT)
    lines = open(master, encoding="latin-1").read().split("\n")
    for change in changes:
        lines = merge(lines, open(change, encoding="latin-1").read())
    web = Web(lines)
    tokens = web.expand()
    block = Parser(tokens, web).whole()
    # Pascal's own constants are as good as WEB's.
    for name, node in block["consts"]:
        web.constants[name] = node
    open(out, "w").write(Rust(web, block).program() + "\n")
    print(f"{len(block['routines'])} routines, {len(block['vars'])} globals, {len(web.pool)} strings")


if __name__ == "__main__":
    main()
