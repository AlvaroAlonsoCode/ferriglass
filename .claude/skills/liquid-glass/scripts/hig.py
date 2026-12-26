#!/usr/bin/env python3
"""Print a page of Apple's Human Interface Guidelines as text: hig.py materials"""
import json
import re
import subprocess
import sys

BASE = "https://developer.apple.com/tutorials/data/design/human-interface-guidelines/"


def text(parts, refs):
    out = ""
    for part in parts or []:
        kind = part.get("type")
        if kind == "text":
            out += part["text"]
        elif kind == "codeVoice":
            out += f"`{part['code']}`"
        elif kind == "reference":
            out += refs.get(part["identifier"], {}).get("title", "")
        else:
            out += text(part.get("inlineContent"), refs)
    return out


def show(blocks, refs, prefix=""):
    for block in blocks or []:
        kind = block.get("type")
        if kind == "heading":
            print(f"\n{'#' * block['level']} {block['text']}")
        elif kind == "paragraph":
            line = text(block["inlineContent"], refs).strip()
            if line:
                print(prefix + line)
        elif kind in ("unorderedList", "orderedList"):
            for item in block["items"]:
                show(item["content"], refs, prefix + "- ")
        elif kind == "table":
            for row in block["rows"]:
                cells = [" ".join(text(b.get("inlineContent"), refs) for b in c) for c in row]
                print(prefix + " | ".join(cells))
        elif kind == "aside":
            show(block["content"], refs, prefix + "> ")
        elif kind == "tabNavigator":
            for tab in block["tabs"]:
                show(tab["content"], refs, prefix)
        elif kind == "row":
            for column in block["columns"]:
                show(column["content"], refs, prefix)


def main():
    if len(sys.argv) != 2 or not re.fullmatch(r"[a-z0-9-]+", sys.argv[1]):
        sys.exit("usage: hig.py <page>, such as materials, color, buttons or sidebars")
    # curl, because Python on macOS often has no certificates set up.
    result = subprocess.run(
        ["curl", "-fsSL", "--max-time", "30", f"{BASE}{sys.argv[1]}.json"],
        capture_output=True,
        text=True,
        encoding="utf-8",
    )
    if result.returncode != 0:
        sys.exit(f"could not read '{sys.argv[1]}': {result.stderr.strip()}")
    page = json.loads(result.stdout)
    for section in page.get("primaryContentSections", []):
        show(section.get("content"), page.get("references", {}))


if __name__ == "__main__":
    main()
