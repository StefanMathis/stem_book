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
    r"^(?:<!-- tutorial: (?P<step>\w+)(?P<args>(?: [\w.-]+)*) -->\n)?"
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


def cargo(project, env, location, *args, expected_error=None):
    result = subprocess.run(
        ["cargo", *args, "--offline", "--quiet"],
        cwd=project,
        env=env,
        capture_output=True,
        text=True,
    )
    if expected_error is not None:
        if not result.returncode or not re.search(expected_error, result.stderr):
            raise SystemExit(f"{location}: expected {expected_error!r}\n{result.stdout}{result.stderr}")
    elif result.returncode:
        raise SystemExit(f"{location}: cargo {' '.join(args)} failed\n{result.stderr}")
    return result.stdout


def check_tutorial(items, source, examples):
    """Compile the documented program after each append, and run each main."""
    starter_main = 'fn main() { println!("Hello, world!"); }\n'
    parts = []
    materials = []
    machine = []
    extension = []
    base_manifest = None
    plot_manifest = None
    plot_main = None
    figures = {}
    finished = False
    with TemporaryDirectory() as temporary:
        project = Path(temporary)
        manifest = project / "Cargo.toml"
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
                if step == "manifest" and language == "toml" and base_manifest is None:
                    base_manifest = code
                    manifest.write_text(code, encoding="utf-8")
                    continue
                if step == "plot_dependencies" and language == "toml" and base_manifest is not None:
                    plot_manifest = base_manifest.partition("[dependencies]")[0] + code
                    continue
                if step is None and language != "rust":
                    continue
                if base_manifest is None or language != "rust" or step not in (
                    "append", "experiment", "extension", "extension_experiment", "main",
                    "plot_experiment",
                ):
                    raise SystemExit(f"{location}: expected a marked tutorial code block")
                if finished and step not in ("experiment", "plot_experiment"):
                    raise SystemExit(f"{location}: only experiments may follow the finished main")

                if step == "plot_experiment":
                    if plot_manifest is None or not fence.group("args"):
                        raise SystemExit(f"{location}: declare plotting dependencies and SVG outputs")
                    manifest.write_text(plot_manifest, encoding="utf-8")
                code = INCLUDE.sub(lambda match: read_include(source / path, *match.groups()), code)
                if step in ("append", "extension"):
                    target = parts if step == "append" else extension
                    target.append(code)
                    if step == "append":
                        # Keep the reader's actual snippets for the subsequent refactoring.
                        destination = materials if path.name == "materials.md" else machine
                        destination.append(code)
                    main, command = starter_main, "check"
                else:
                    main, command = code, "run"
                    finished = step == "main" or finished
                # The ordinary tutorial must still work if the reader skips the extension.
                extra = extension if step in ("extension", "extension_experiment") else []
                main_file.write_text("\n".join([*parts, *extra, main]), encoding="utf-8")
                result = cargo(project, env, location, command)
                output = result if command == "run" else None
                if step == "plot_experiment":
                    plot_main = code
                    # The next ordinary experiment must still work without Cairo.
                    manifest.write_text(base_manifest, encoding="utf-8")
                    for name in fence.group("args").split():
                        image = project / name
                        if not image.is_file():
                            raise SystemExit(f"{location}: plotting experiment did not write {name}")
                        figures[name] = image.read_bytes()
        if base_manifest is None or not parts or not finished:
            raise SystemExit("Tutorial must provide a project manifest, construction code and final main")

        main_file.unlink()
        check_library(items, source, project, env, materials, machine, plot_manifest, plot_main, figures)
    return figures


def check_copper_experiment(project, env, location, original):
    """Switch from A to B in the reader's copy, then restore the original cage materials."""
    binary = project / "src/bin/compare_rotors.rs"
    code = binary.read_text(encoding="utf-8")
    lines = code.splitlines(keepends=True)
    for i, line in enumerate(lines):
        if line.strip().startswith("// A:"):
            for j in range(i + 1, i + 4):
                lines[j] = lines[j].replace("let ", "// let ", 1)
        elif line.strip().startswith("// B:"):
            lines[i + 1] = lines[i + 1].replace("// let ", "let ", 1)
    binary.write_text("".join(lines), encoding="utf-8")
    try:
        copper = cargo(project, env, location, "run", "--bin", "compare_rotors")
    finally:
        binary.write_text(code, encoding="utf-8")

    # Only the HEFIE2 correction factors at 50 and 300 Hz should change.
    expected = original.splitlines()
    for i, factor in [(-2, "1.34"), (-1, "3.36")]:
        expected[i] = expected[i].rsplit(" ", 1)[0] + " " + factor
    if copper.splitlines() != expected:
        raise SystemExit(f"{location}: unexpected copper comparison:\n{copper}")


def check_magnet_experiments(project, env, location):
    """Vary each magnet count independently, then run the restored example."""
    module = project / "src/machines/linear_spm.rs"
    code = module.read_text(encoding="utf-8")

    def change_count(direction, old, new):
        prefix = f"let num_{direction} = NonZeroUsize::new"
        original = f"{prefix}({old})"
        if code.count(original) != 1:
            raise SystemExit(f"{location}: cannot locate the {direction} magnet count")
        module.write_text(code.replace(original, f"{prefix}({new})"), encoding="utf-8")

    try:
        change_count("axial", 1, 2)
        segmented = cargo(project, env, location, "run", "--bin", "linear_spm")
        change_count("tangential", 2, 3)
        cargo(project, env, location, "run", "--bin", "linear_spm",
              expected_error=r"AssemblyFailure.*SurfaceMagnet.*SurfaceMagnet.*Overlap")
    finally:
        module.write_text(code, encoding="utf-8")
    original = cargo(project, env, location, "run", "--bin", "linear_spm")
    if segmented != original.replace("20 surface magnets", "40 surface magnets") or segmented == original:
        raise SystemExit(f"{location}: unexpected axial segmentation result:\n{segmented}")
    return original


def check_library(items, source, project, env, materials, machine, plot_manifest, plot_main, figures):
    """Move the construction steps into modules and run the documented binaries."""
    src = project / "src"
    (src / "machines").mkdir()
    (src / "bin").mkdir()
    manifest = project / "Cargo.toml"
    base_manifest = manifest.read_text(encoding="utf-8")
    pages = dict(chapters(items))
    library = Path("refactoring_our_cargo_project.md")
    more = Path("more_examples.md")
    lib_file = src / "lib.rs"
    material_file = src / "materials.rs"

    def check_page(path, omit=None):
        output = None
        binaries = set()
        content = pages[path]
        skip = False
        for fence in FENCE.finditer(content):
            step, language, code = fence.group("step", "language", "code")
            if language != "rust" and step is None:
                continue
            name = (fence.group("args") or "").strip()
            if step == "add_materials":
                skip = name == omit
            if skip:
                continue
            line = content.count("\n", 0, fence.start()) + 1
            location = f"{path}:{line}"
            if step == "output" and language == "text":
                if output != code:
                    raise SystemExit(f"{location}: expected {code!r}, got {output!r}")
                output = None
                continue
            if output is not None:
                raise SystemExit(f"{location}: missing expected output for preceding binary")
            if language != "rust":
                raise SystemExit(f"{location}: expected Rust code")
            code = INCLUDE.sub(lambda m: read_include(source / path, *m.groups()), code)
            if step == "materials":
                material_file.write_text("\n".join([code, *materials]), encoding="utf-8")
            elif step == "machine":
                (src / "machines/fls_364_v1.rs").write_text("\n".join([code, *machine]), encoding="utf-8")
            elif step == "library":
                lib_file.write_text(code, encoding="utf-8")
                cargo(project, env, location, "check", "--lib")
            elif step == "plot_imports":
                if not plot_main or not plot_manifest:
                    raise SystemExit(f"{location}: missing plotting experiment")
                plot_file = src / "bin/plot.rs"
                plot_file.write_text(code + "\n" + plot_main, encoding="utf-8")
                manifest.write_text(plot_manifest, encoding="utf-8")
                for filename in figures:
                    (project / filename).unlink()
                cargo(project, env, location, "run", "--bin", "plot")
                for filename, original in figures.items():
                    if (project / filename).read_bytes() != original:
                        raise SystemExit(f"{location}: refactoring changed {filename}")
                plot_file.unlink()
                manifest.write_text(base_manifest, encoding="utf-8")
            elif step == "add_materials":
                with material_file.open("a", encoding="utf-8") as file:
                    file.write("\n" + code)
            elif step == "module":
                module = src / "machines" / f"{name}.rs"
                if not module.exists():
                    declaration = f"pub mod {name};"
                    if f"`{declaration}`" not in content[:fence.start()]:
                        raise SystemExit(f"{location}: missing inline `{declaration}`")
                    lib = lib_file.read_text(encoding="utf-8")
                    first = "pub mod fls_364_v1;"
                    lib_file.write_text(lib.replace(first, first + "\n    " + declaration), encoding="utf-8")
                with module.open("a", encoding="utf-8") as file:
                    file.write(code + "\n")
                cargo(project, env, location, "check", "--lib")
            elif step == "bin":
                (src / "bin" / f"{name}.rs").write_text(code, encoding="utf-8")
                if name == "linear_spm" and omit is None:
                    output = check_magnet_experiments(project, env, location)
                else:
                    output = cargo(project, env, location, "run", "--bin", name)
                if name == "compare_rotors" and omit is None:
                    check_copper_experiment(project, env, location, output)
                binaries.add(name)
            else:
                raise SystemExit(f"{location}: unexpected tutorial step {step!r}")
        if output is not None:
            raise SystemExit(f"{path}: missing output after last binary")
        return binaries

    if check_page(library) != {"fls_364_v1"}:
        raise SystemExit(f"{library}: missing FLS-364 V1 executable")
    # Both optional machines must also work in isolation.
    base_lib = lib_file.read_bytes()
    base_materials = material_file.read_bytes()
    for omitted in ("linear_spm", "hefie2", None):
        binaries = check_page(more, omitted)
        expected = {"hefie2", "linear_spm"} - {omitted}
        if "hefie2" in expected:
            expected.add("compare_rotors")
        if binaries != expected:
            raise SystemExit(f"{more}: expected binaries {expected}, got {binaries}")
        cargo(project, env, more, "check", "--bins")
        if omitted:
            for name in binaries:
                (src / "bin" / f"{name}.rs").unlink()
                (src / "machines" / f"{name}.rs").unlink(missing_ok=True)
            lib_file.write_bytes(base_lib)
            material_file.write_bytes(base_materials)


def generate_figures(examples, destination, tutorial_figures):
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
        # Publish the actual cross sections produced by the reader's program.
        for name, data in tutorial_figures.items():
            (Path(temporary) / name).write_bytes(data)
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
    examples = root / "book_examples"
    tutorial_figures = check_tutorial(book["items"], source, examples)
    generate_figures(examples, source / "img" / "generated", tutorial_figures)
    json.dump(book, sys.stdout)
