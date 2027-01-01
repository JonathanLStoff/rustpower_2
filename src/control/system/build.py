#!/usr/bin/env python3
"""Builds the three programs of the computer from the sources beside this file:
  boot.asm                 -> ../rpcboot.bin              the boot program, copied to $0400 at every cold start
  kernel.fs                -> ../../machine/redforth.img  RustForth, the boot disk
  kernel.fs + extra.fs     -> ../../machine/redforthxp.img the extra disk
Run: python build.py"""
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
LOAD = 0x0800
SECTOR = 128

PLAIN = {
    "nxt": 0x02, "php": 0x08, "rhi": 0x0B, "clc": 0x18, "rhx": 0x1B, "plp": 0x28, "rli": 0x2B, "sec": 0x38, "rlx": 0x3B,
    "nxa": 0x42, "pha": 0x48, "rha": 0x4B, "phy": 0x5A, "rhy": 0x5B, "txi": 0x5C, "rts": 0x60, "pla": 0x68, "rla": 0x6B,
    "ply": 0x7A, "rly": 0x7B, "dey": 0x88, "txa": 0x8A, "txr": 0x8B, "zea": 0x8F, "tya": 0x98, "txs": 0x9A, "sea": 0x9F,
    "tay": 0xA8, "tax": 0xAA, "trx": 0xAB, "tda": 0xAF, "tsx": 0xBA, "tad": 0xBF, "iny": 0xC8, "dex": 0xCA, "wai": 0xCB,
    "pld": 0xCF, "cld": 0xD8, "phx": 0xDA, "stp": 0xDB, "tix": 0xDC, "phd": 0xDF, "inx": 0xE8, "xba": 0xEB, "plx": 0xFA,
    "xce": 0xFB,
}
BRANCH = {"bpl": 0x10, "bmi": 0x30, "bvc": 0x50, "bvs": 0x70, "bra": 0x80, "bcc": 0x90, "bcs": 0xB0, "bne": 0xD0, "beq": 0xF0}
GROUP = {"ora": 0, "and": 1, "eor": 2, "adc": 3, "sta": 4, "lda": 5, "cmp": 6, "sbc": 7}
OTHER = {
    "inc": {"a": 0x1A, "z": 0xE6, "w": 0xEE}, "dec": {"a": 0x3A, "z": 0xC6, "w": 0xCE},
    "asl": {"a": 0x0A, "z": 0x06}, "lsr": {"a": 0x4A, "z": 0x46}, "ror": {"a": 0x6A, "z": 0x66},
    "stz": {"z": 0x64, "w": 0x9C}, "stx": {"z": 0x86, "w": 0x8E}, "sty": {"z": 0x84, "w": 0x8C},
    "ldx": {"#": 0xA2, "z": 0xA6, "w": 0xAE}, "ldy": {"#": 0xA0, "z": 0xA4, "w": 0xAC},
    "cpx": {"#": 0xE0, "z": 0xE4}, "cpy": {"#": 0xC0, "z": 0xC4}, "mul": {"z": 0x0F}, "div": {"z": 0x4F},
    "jmp": {"w": 0x4C, "i": 0x6C}, "jsr": {"w": 0x20}, "ent": {"w": 0x22}, "pea": {"w": 0xF4},
}


class Image:
    def __init__(self, org):
        self.org, self.out, self.names, self.fixes, self.wide = org, bytearray(), {}, [], True

    @property
    def pc(self):
        return self.org + len(self.out)

    def byte(self, value):
        self.out.append(value & 0xFF)

    def word(self, value):
        self.byte(value)
        self.byte(value >> 8)

    def later(self, text, kind, scope=""):
        self.fixes.append((len(self.out), text, kind, scope))
        self.out += bytes(1 if kind == "rel" else 2)

    def value(self, text, scope=""):
        total = 0
        for sign, term in re.findall(r"([+-]?)([^+-]+)", text):
            term = term.strip()
            if term.startswith("$"):
                found = int(term[1:], 16)
            elif term.isdigit():
                found = int(term)
            else:
                found = self.names.get(scope + term, self.names.get(term))
                if found is None:
                    return None
            total += -found if sign == "-" else found
        return total

    def finish(self):
        for at, text, kind, scope in self.fixes:
            value = self.value(text, scope)
            if value is None:
                raise SystemExit(f"no such name: {text} ({scope})")
            if kind == "rel":
                by = value - (self.org + at + 1)
                if not -128 <= by < 128:
                    raise SystemExit(f"branch too far: {text} ({scope}) {by}")
                self.out[at] = by & 0xFF
            else:
                self.out[at : at + 2] = (value & 0xFFFF).to_bytes(2, "little")
        return bytes(self.out)

    def line(self, text, scope=""):
        text = re.sub(r"\s*;.*$", "", text).strip()
        if not text:
            return
        if found := re.match(r"(\w+):\s*(.*)$", text):
            self.names[scope + found[1]] = self.pc
            return self.line(found[2], scope)
        if found := re.match(r"(\w+)\s*=\s*(.+)$", text):
            self.names[found[1]] = self.value(found[2])
            return
        op, _, rest = text.partition(" ")
        rest = rest.strip()
        if op == ".text":
            self.out += re.match(r'"(.*)"$', rest)[1].encode("ascii")
        elif op == ".str":
            words = re.match(r'"(.*)"$', rest)[1].encode("ascii")
            self.byte(len(words))
            self.out += words
        elif op == ".byte":
            for part in rest.split(","):
                self.byte(self.value(part.strip()))
        elif op == ".word":
            for part in rest.split(","):
                self.later(part.strip(), "word", scope)
        elif op in ("rep", "sep"):
            bits = self.value(rest.lstrip("#"))
            self.byte(0xC2 if op == "rep" else 0xE2)
            self.byte(bits)
            if bits & 0x20:
                self.wide = op == "rep"
        elif op == "mmu":
            self.byte(0xEF)
            self.byte(self.value(rest))
        elif op in PLAIN and not rest:
            self.byte(PLAIN[op])
        elif op in BRANCH:
            self.byte(BRANCH[op])
            self.later(rest, "rel", scope)
        else:
            self.operand(op, rest, scope)

    def operand(self, op, rest, scope):
        def sized(mode, text):
            if mode == "#":
                if op in GROUP and not self.wide:
                    self.byte(self.value(text, scope))
                else:
                    self.later(text, "word", scope)
            elif mode in ("w", "i"):
                self.later(text, "word", scope)
            elif mode != "a":
                self.byte(self.value(text, scope))

        shapes = [
            (r"#(.+)$", "#"), (r"\((.+),s\),y$", "sy"), (r"\((.+)\),y$", "zy"), (r"\((.+)\)$", "i"),
            (r"(.+),s$", "s"), (r"(.+),r$", "r"), (r"(.+),x$", "wx"), (r"(.+)$", "w"), (r"$", "a"),
        ]
        for shape, mode in shapes:
            if found := re.match(shape, rest):
                break
        text = found[1].strip() if found.groups() else ""
        known = self.value(text, scope) if text else None
        if mode == "w" and known is not None and known < 256 and op not in ("jmp", "jsr", "ent", "pea"):
            mode = "z"
        if op in GROUP:
            code = {"s": 3, "z": 5, "r": 7, "#": 9, "w": 0xD, "zy": 0x11, "i": 0x12, "sy": 0x13, "wx": 0x1D}[mode]
            self.byte(GROUP[op] << 5 | code)
            if mode == "wx":
                return self.later(text, "word", scope)
            return sized("z" if mode == "i" else mode, text)
        if mode not in OTHER.get(op, {}):
            raise SystemExit(f"cannot assemble: {op} {rest}")
        self.byte(OTHER[op][mode])
        sized(mode, text)


class Forth(Image):
    """A kernel source: `code NAME ... end` holds machine code, `: NAME ... ;` a threaded word,
    `zvar NAME address` a variable of page zero, `asm ... end` code without a name,
    `hidden NAME ...` the words that only the system itself uses: they go in without their names."""

    def __init__(self):
        super().__init__(LOAD)
        self.words, self.link, self.hidden = {}, 0, set()

    def header(self, name, now=False):
        if name not in self.hidden:
            at = self.pc
            self.word(self.link)
            self.byte(len(name) | (0x80 if now else 0))
            self.out += name.encode("ascii")
            self.link = at
        self.words[name] = self.names[f"w.{name}"] = self.pc

    def cell(self, name):
        if name not in self.words:
            raise SystemExit(f"no such word: {name}")
        self.word(self.words[name])

    def literal(self, value):
        self.cell("LIT")
        self.word(value)

    def patch(self, at):
        self.out[at : at + 2] = self.pc.to_bytes(2, "little")

    def hole(self, name):
        self.cell(name)
        self.word(0)
        return len(self.out) - 2

    def thread(self, body, own):
        marks = []
        words = re.findall(r'\(\s[^)]*\)|[.S]"\s[^"]*"|\S+', body)
        words = iter([w for w in words if not w.startswith("( ")])
        for word in words:
            if word[:2] in ('."', 'S"') and len(word) > 2:
                text = word[3:-1]
                self.cell(word[0] == "." and '(.")' or '(S")')
                self.byte(len(text))
                self.out += text.encode("ascii")
            elif word == "IF":
                marks.append(self.hole("0BRANCH"))
            elif word == "ELSE":
                hole = self.hole("BRANCH")
                self.patch(marks.pop())
                marks.append(hole)
            elif word == "THEN":
                self.patch(marks.pop())
            elif word == "BEGIN":
                marks.append(self.pc)
            elif word in ("UNTIL", "AGAIN"):
                self.cell("0BRANCH" if word == "UNTIL" else "BRANCH")
                self.word(marks.pop())
            elif word == "WHILE":
                marks.insert(-1, self.hole("0BRANCH"))
            elif word == "REPEAT":
                self.cell("BRANCH")
                self.word(marks.pop())
                self.patch(marks.pop())
            elif word in ("DO", "?DO"):
                marks += [self.hole(f"({word})"), self.pc]
            elif word in ("LOOP", "+LOOP"):
                self.cell(f"({word})")
                self.word(marks.pop())
                self.patch(marks.pop())
            elif word == "[']":
                self.literal(self.words[next(words)])
            elif word == "[CHAR]":
                self.literal(ord(next(words)))
            elif word == "RECURSE":
                self.word(own)
            elif word in self.words:
                self.cell(word)
            elif re.fullmatch(r"-?\d+|\$[0-9A-Fa-f]+", word):
                self.literal(int(word[1:], 16) if word[0] == "$" else int(word))
            else:
                raise SystemExit(f"no such word: {word}")
        if marks:
            raise SystemExit(f"open structure in {body[:60]}")
        self.cell("EXIT")

    def source(self, text):
        lines = iter(text.splitlines())
        for line in lines:
            line = re.sub(r"(^|\s)\\\s.*$", "", line).rstrip()
            first, *rest = line.split() or [""]
            if not first:
                continue
            if first == "hidden":
                self.hidden |= set(rest)
            elif first == "zvar":
                self.names[rest[2] if rest[2:] else rest[0]] = at = self.value(rest[1])
                self.header(rest[0])
                self.line(f"pea {at}")
                self.line("nxt")
            elif first in ("code", "asm"):
                scope = f"{rest[0]}." if rest else ""
                if first == "code":
                    self.header(rest[0])
                for inner in lines:
                    if inner.strip() == "end":
                        break
                    if not inner.startswith("\\ "):
                        self.line(inner, scope)
            elif first in (":", "now:"):
                while not re.search(r"(^|\s);$", line):
                    line += " " + re.sub(r"(^|\s)\\\s.*$", "", next(lines)).strip()
                name, body = re.match(r"\S+\s+(\S+)\s+(.*)\s*;$", line).groups()
                name = {"<backslash>": "\\"}.get(name, name)
                self.header(name, first == "now:")
                own = self.pc
                self.byte(OTHER["ent"]["w"])
                self.cell("(STEP)")
                self.thread(body, own)
            else:
                raise SystemExit(f"what is this: {line}")

    def disk(self):
        self.names |= {"sectors": 0, "start": self.names["cold"], "free": self.pc, "last": self.link}
        self.names["sectors"] = -(-len(self.out) // SECTOR)
        if self.pc > 0x2000:
            raise SystemExit(f"the system ends at {self.pc:04x}: no room is left on a computer without modules")
        data = self.finish()
        return data + bytes(-len(data) % SECTOR)


def main():
    read = lambda name: (HERE / name).read_text(encoding="utf-8")
    boot = Image(0x0400)
    for line in read("boot.asm").splitlines():
        boot.line(line)
    rom = boot.finish()
    if len(rom) > 0x0400:
        raise SystemExit(f"the boot program is {len(rom)} bytes, over 1024")
    (HERE.parent / "rpcboot.bin").write_bytes(rom)
    print("boot", len(rom))
    for name, sources in (("redforth", ["kernel.fs", "basic.fs"]), ("redforthxp", ["kernel.fs", "extra.fs"])):
        system = Forth()
        title = {"redforth": "basic disk", "redforthxp": "extra disk"}[name]
        for source in sources:
            system.source(read(source).replace("@TITLE@", title))
        system.source(read("start.fs").replace("@TITLE@", title))
        data = system.disk()
        (HERE.parents[1] / "machine" / f"{name}.img").write_bytes(data)
        print(name, len(data), "bytes,", len(system.words), "words")


if __name__ == "__main__":
    main()
