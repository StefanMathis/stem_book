"""Verify the companion examples and generate figures for mdBook."""

import json
import re
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


INCLUDE = re.compile(r"{{#include\s+([^:\s}]+)(?::([\w-]+))?\s*}}")


def check_includes(items, source):
    for item in items:
        if "Chapter" not in item:
            continue
        chapter = item["Chapter"]
        path = source / chapter["source_path"]
        for filename, anchor in INCLUDE.findall(chapter["content"]):
            included = path.parent / filename
            if not included.is_file():
                raise SystemExit(f"{path}: missing include {filename}")
            if anchor:
                contents = included.read_text(encoding="utf-8")
                _, marker, rest = contents.partition(f"ANCHOR: {anchor}\n")
                snippet, end, _ = rest.partition(f"ANCHOR_END: {anchor}\n")
                if not marker or not end or not snippet.strip():
                    raise SystemExit(f"{path}: missing or empty anchor {filename}:{anchor}")
        check_includes(chapter["sub_items"], source)


def generate_figures(examples, destination):
    with TemporaryDirectory() as temporary:
        subprocess.run(
            ["cargo", "run", "--locked", "--features", "plot", "--example", "plot",
             "--", "--book-figures", temporary],
            cwd=examples,
            stdout=sys.stderr,
            check=True,
        )
        destination.mkdir(parents=True, exist_ok=True)
        for figure in Path(temporary).glob("*.svg"):
            output = destination / figure.name
            svg = figure.read_bytes()
            # Avoid triggering a rebuild in `mdbook serve` for unchanged figures.
            if not output.exists() or output.read_bytes() != svg:
                output.write_bytes(svg)


if __name__ == "__main__":
    if sys.argv[1:2] == ["supports"]:
        sys.exit(0)

    context, book = json.load(sys.stdin)
    root = Path(context["root"])
    source = root / context["config"]["book"].get("src", "src")
    check_includes(book["items"], source)
    subprocess.run(
        ["cargo", "test", "--locked", "--all-targets", "--all-features"],
        cwd=root / "examples",
        stdout=sys.stderr,
        check=True,
    )
    generate_figures(root / "examples", source / "img" / "generated")
    json.dump(book, sys.stdout)
