#!/usr/bin/env python3
"""Print a page of Apple's documentation as text.

    hig.py materials                      a page of the Human Interface Guidelines
    hig.py swiftui/glasseffectcontainer   any other page, by its path under /documentation
    hig.py https://developer.apple.com/…  either, by its address
"""
import re
import subprocess
import sys

SITE = "https://developer.apple.com/"


def address(page):
    path = page.removeprefix(SITE).split("#")[0].split("?")[0].strip("/")
    if not re.fullmatch(r"[A-Za-z0-9_():,.-]+(/[A-Za-z0-9_():,.-]+)*", path) or ".." in path:
        return None
    if path.startswith(("design/", "documentation/")):
        return f"{SITE}{path}.md"
    if "/" in path:
        return f"{SITE}documentation/{path}.md"
    return f"{SITE}design/human-interface-guidelines/{path}.md"


def clean(page):
    """Leave out the metadata, the pictures and the footer."""
    page = re.sub(r"\A\s*<!--.*?-->\s*", "", page, flags=re.S)
    page = re.sub(r"^!\[.*\]\(.*\)\n?", "", page, flags=re.M)
    page = re.split(r"\n---\s*\n+Copyright ", page)[0]
    return re.sub(r"\n{3,}", "\n\n", page).strip()


def main():
    url = address(sys.argv[1]) if len(sys.argv) == 2 else None
    if url is None:
        sys.exit(__doc__.strip())
    # curl, because Python on macOS often has no certificates set up.
    result = subprocess.run(
        ["curl", "-fsSL", "--max-time", "30", url],
        capture_output=True,
        text=True,
        encoding="utf-8",
    )
    if result.returncode != 0:
        sys.exit(f"could not read {url}: {result.stderr.strip()}")
    print(clean(result.stdout))


if __name__ == "__main__":
    main()
