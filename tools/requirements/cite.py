#!/usr/bin/env python3
"""Fill in / verify `pdf_page` for every citation in data/requirements.

Each citation is a one-line inline table with `quote` and `pdf_page`. The script looks the quote up
in the source's text copy (the `local_text` file of sources.toml, found in --specs-dir, default
/mnt/project-files/aircraft-app/books/specs), page by page (pages are marked
`=== [PDF PAGE n] ===`), compares whitespace-insensitively and case-insensitively, and:

  cite.py            rewrite pdf_page = 0 (or a wrong page) to the page where the quote is found
  cite.py --check    exit 1 if any quote is missing or its page is wrong (no rewriting)

A citation whose quote is not found, or found on several pages with the cited one not among them,
is reported. Run with -I if the data directory is untrusted.
"""
import argparse
import re
import sys
from pathlib import Path

import tomllib

ROOT = Path(__file__).resolve().parents[2] / "data" / "requirements"
MARK = re.compile(r"^=== \[PDF PAGE (\d+)\] ===$", re.MULTILINE)


def norm(s):
    s = s.replace("’", "'").replace("‘", "'").replace("“", '"').replace("”", '"')
    return re.sub(r"\s+", " ", s).strip().lower()


def load_pages(path):
    text = path.read_text(encoding="utf-8", errors="replace")
    parts = MARK.split(text)
    pages = {}
    for i in range(1, len(parts), 2):
        pages[int(parts[i])] = norm(parts[i + 1])
    return pages


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--specs-dir", default="/mnt/project-files/aircraft-app/books/specs")
    a = ap.parse_args()
    reg = {}
    for f in sorted(ROOT.rglob("*.toml")):
        d = tomllib.loads(f.read_text(encoding="utf-8"))
        for s in d.get("source", []):
            reg[s["id"]] = s
    cache, bad, changed = {}, 0, 0
    line_re = re.compile(r"\{ doc = \"([^\"]+)\".*?quote = \"((?:[^\"\\]|\\.)*)\", pdf_page = (\d+) \}")
    for f in sorted(ROOT.rglob("*.toml")):
        lines = f.read_text(encoding="utf-8").split("\n")
        out = []
        for ln in lines:
            m = line_re.search(ln)
            if not m:
                out.append(ln)
                continue
            doc, quote, page = m.group(1), m.group(2).replace('\\"', '"').replace("\\\\", "\\"), int(m.group(3))
            src = reg.get(doc)
            if not src or not src.get("local_text"):
                out.append(ln)  # books: no page index available
                continue
            if doc not in cache:
                p = Path(a.specs_dir) / src["local_text"]
                cache[doc] = load_pages(p)
            hits = [n for n, t in cache[doc].items() if norm(quote) in t]
            if not hits:
                print(f"{f.name}: quote not found in {doc}: {quote[:70]!r}")
                bad += 1
                out.append(ln)
                continue
            if page in hits and not quote.lower().startswith('figure b-'):
                out.append(ln)
                continue
            new = hits[-1] if quote.lower().startswith('figure b-') else hits[0]
            if page == new:
                out.append(ln)
                continue
            if a.check:
                print(f"{f.name}: wrong page {page}, quote is on {hits}: {quote[:60]!r}")
                bad += 1
                out.append(ln)
            else:
                out.append(ln[: m.start(3)] + str(new) + ln[m.end(3):])
                changed += 1
        if not a.check:
            f.write_text("\n".join(out), encoding="utf-8")
    print(f"{changed} page(s) written, {bad} problem(s)")
    sys.exit(1 if bad else 0)


main()
