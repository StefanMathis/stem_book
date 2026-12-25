"""Internal mdBook preprocessor. Run `mdbook build` from the book root.

mdBook supplies the build context and book as JSON on standard input. Before
mdBook expands includes, we validate the snippets, test the companion crate,
compile the tutorial step by step and check the experiments' expected output.
We then regenerate the SVGs and CSVs and return the unchanged book as JSON
on standard output. Diagnostics go to standard error.
"""

import json
import re
import subprocess
import sys
from os import environ
from pathlib import Path
from tempfile import TemporaryDirectory
from textwrap import dedent


INCLUDE = re.compile(r"{{#include\s+([^:\s}]+)(?::([\w-]+))?\s*}}")
FENCE = re.compile(
    r"^(?:<!-- tutorial: (?P<step>\w+) -->\n)?"
    r"```(?P<language>\w+)\n(?P<code>.*?)^```$",
    re.MULTILINE | re.DOTALL,
)
ANCHOR_LINE = re.compile(r"^.*\bANCHOR(?:_END)?: [\w-]+\s*$", re.MULTILINE)


def chapters(items):
    for item in items:
        if "Chapter" in item:
            chapter = item["Chapter"]
            yield Path(chapter["source_path"]), chapter["content"]
            yield from chapters(chapter["sub_items"])


def read_include(path, filename, anchor):
    included = path.parent / filename
    if not included.is_file():
        raise SystemExit(f"{path}: missing include {filename}")
    contents = included.read_text(encoding="utf-8")
    if not anchor:
        return contents
    _, marker, rest = contents.partition(f"ANCHOR: {anchor}\n")
    snippet, end, _ = rest.partition(f"ANCHOR_END: {anchor}\n")
    if not marker or not end:
        raise SystemExit(f"{path}: missing anchor {filename}:{anchor}")
    # Exclude the end marker's line prefix and any nested anchor comments.
    snippet = dedent(ANCHOR_LINE.sub("", snippet.rsplit("\n", 1)[0])).strip("\n")
    if not snippet.strip():
        raise SystemExit(f"{path}: empty anchor {filename}:{anchor}")
    return snippet


def check_includes(items, source):
    for path, content in chapters(items):
        for filename, anchor in INCLUDE.findall(content):
            read_include(source / path, filename, anchor)


def check_tutorial(items, source, examples):
    """Compile the documented program after each append, and run each main."""
    starter_main = 'fn main() { println!("Hello, world!"); }\n'
    parts = []
    extension = []
    manifest = None
    finished = False
    with TemporaryDirectory() as temporary:
        project = Path(temporary)
        main_file = project / "src" / "main.rs"
        main_file.parent.mkdir()
        (project / "Cargo.lock").write_bytes((examples / "Cargo.lock").read_bytes())
        env = {**environ, "CARGO_TARGET_DIR": str(examples / "target")}

        for path, content in chapters(items):
            if path != Path("machine_description.md") and path.parts[0] != "machine_description":
                continue
            output = None
            for fence in FENCE.finditer(content):
                step, language, code = fence.group("step", "language", "code")
                line = content.count("\n", 0, fence.start()) + 1
                location = f"{path}:{line}"
                if step == "output" and language == "text":
                    if code != output:
                        raise SystemExit(f"{location}: expected {code!r}, got {output!r}")
                    output = None
                    continue
                if step == "manifest" and language == "toml" and manifest is None:
                    manifest = project / "Cargo.toml"
                    manifest.write_text(code, encoding="utf-8")
                    continue
                if step is None and language != "rust":
                    continue
                if manifest is None or language != "rust" or step not in (
                    "append", "experiment", "extension", "extension_experiment", "main"
                ):
                    raise SystemExit(f"{location}: expected a marked tutorial code block")
                if finished and step != "experiment":
                    raise SystemExit(f"{location}: only experiments may follow the finished main")

                code = INCLUDE.sub(lambda match: read_include(source / path, *match.groups()), code)
                if step in ("append", "extension"):
                    target = parts if step == "append" else extension
                    target.append(code)
                    main, command = starter_main, "check"
                else:
                    main, command = code, "run"
                    finished = step == "main" or finished
                # The ordinary tutorial must still work if the reader skips the extension.
                extra = extension if step in ("extension", "extension_experiment") else []
                main_file.write_text("\n".join([*parts, *extra, main]), encoding="utf-8")
                result = subprocess.run(
                    ["cargo", command, "--offline", "--quiet"],
                    cwd=project,
                    env=env,
                    capture_output=True,
                    text=True,
                )
                if result.returncode:
                    raise SystemExit(f"{location}: copied tutorial code failed\n{result.stderr}")
                output = result.stdout if command == "run" else None
    if manifest is None or not parts or not finished:
        raise SystemExit("Tutorial must provide a project manifest, construction code and final main")


def generate_figures(examples, destination):
    with TemporaryDirectory() as temporary:
        subprocess.run(
            [sys.executable, Path(__file__).with_name("generate_logo.py"), temporary],
            check=True,
        )
        subprocess.run(
            ["cargo", "run", "--locked", "--features", "plot", "--example", "plot",
             "--", temporary],
            cwd=examples,
            stdout=sys.stderr,
            check=True,
        )
        subprocess.run(
            [sys.executable, "-B", Path(__file__).with_name("generate_workflow.py"), temporary],
            check=True,
        )
        destination.mkdir(parents=True, exist_ok=True)
        # Keep the CSV inputs so the workflow can be redrawn with Python alone.
        for asset in Path(temporary).iterdir():
            if asset.suffix not in (".svg", ".csv"):
                continue
            output = destination / asset.name
            data = asset.read_bytes()
            # Avoid triggering a rebuild in `mdbook serve` for unchanged files.
            if not output.exists() or output.read_bytes() != data:
                output.write_bytes(data)


if __name__ == "__main__":
    if sys.argv[1:2] == ["supports"]:
        sys.exit(0)

    payload = "" if sys.stdin.isatty() else sys.stdin.read()
    if not payload.strip():
        raise SystemExit(
            "This preprocessor expects JSON from mdBook on standard input.\n"
            "Run `mdbook build` from the book root to check the examples."
        )
    context, book = json.loads(payload)
    root = Path(context["root"])
    source = root / context["config"]["book"].get("src", "src")
    check_includes(book["items"], source)
    subprocess.run(
        ["cargo", "test", "--locked", "--all-targets", "--all-features"],
        cwd=root / "book_examples",
        stdout=sys.stderr,
        check=True,
    )
    check_tutorial(book["items"], source, root / "book_examples")
    generate_figures(root / "book_examples", source / "img" / "generated")
    json.dump(book, sys.stdout)
