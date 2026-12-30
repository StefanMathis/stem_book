"""Internal mdBook preprocessor. Run `mdbook build` from the book root.

mdBook supplies the build context and book as JSON on standard input. Before
mdBook expands includes, we validate the snippets, test the companion crate,
compile the tutorial step by step and check the experiments' expected output.
We then regenerate the SVGs and CSVs and return the unchanged book as JSON
on standard output. Diagnostics go to standard error.
"""

import csv
import json
import re
import subprocess
import sys
from os import environ
from pathlib import Path
from tempfile import TemporaryDirectory
from textwrap import dedent, indent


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
        check_library(items, source, project, env, materials, machine, extension,
                      plot_manifest, plot_main, figures)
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

    # Only the ASM112 correction factors at 50 and 300 Hz should change.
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


def check_library(items, source, project, env, materials, machine, extension,
                  plot_manifest, plot_main, figures):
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
    for omitted in ("linear_spm", "asm112", None):
        binaries = check_page(more, omitted)
        expected = {"asm112", "linear_spm"} - {omitted}
        if "asm112" in expected:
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

    # Start the file-based workflow from the refactoring alone, then check
    # that the added features also work with both optional Rust constructors.
    full_lib = lib_file.read_bytes()
    full_materials = material_file.read_bytes()
    lib_file.write_bytes(base_lib)
    material_file.write_bytes(base_materials)
    page = Path("serialization_and_deserialization.md")
    figures["sweep.csv"] = check_serialization(source / page, pages[page], project, env, extension)
    lib_file.write_bytes(full_lib)
    material_file.write_bytes(full_materials)
    cargo(project, env, page, "check", "--bins")


def check_binary(project, page, executable, *args, expected=None, error=None):
    """Run an already compiled program so input edits cannot trigger a rebuild."""
    result = subprocess.run([executable, *args], cwd=project, capture_output=True, text=True)
    if error:
        if not result.returncode or not re.search(error, result.stderr):
            raise SystemExit(f"{page}: {executable.name}: expected {error!r}\n{result.stderr}")
    elif result.returncode or result.stdout != expected:
        raise SystemExit(f"{page}: {executable.name}: expected {expected!r}\n"
                         f"{result.stdout}{result.stderr}")


def check_sweep(page, blocks, project, env):
    """Check individual designs and run the reader's Python sweep with the same binary."""
    source = project / "asm112.json"
    original = blocks["input asm112.json"]
    (project / "src/bin/displacement.rs").write_text(
        blocks["executable displacement"], encoding="utf-8"
    )
    cargo(project, env, page, "build", "--bin", "displacement")
    executable = Path(env["CARGO_TARGET_DIR"]) / "debug" / (
        "displacement.exe" if sys.platform == "win32" else "displacement"
    )

    def run(description, expected=None, error=None):
        source.write_text(description, encoding="utf-8")
        check_binary(project, page, executable, source.name, expected=expected, error=error)

    run(original, blocks["displacement"])

    # A JSON number uses metres; a string without a unit is dimensionless.
    bare = json.loads("{" + blocks["bare_radius"] + "}")["air_gap_radius"]
    if bare != 0.0515:
        raise SystemExit(f"{page}: expected a bare stator radius of 0.0515 m")
    motor = json.loads(original)

    def with_radius(radius):
        motor["stator"]["core"]["air_gap_radius"] = radius
        return json.dumps(motor)

    for radius in ("0.0515 m", "51.5 g * m / kg", bare):
        run(with_radius(radius), blocks["displacement"])
    run(with_radius(str(bare)), error=r"expected .*m\^1.*found s\^0 m\^0")
    run(with_radius("0.0515 s"), error=r"expected .*m\^1.*found s\^1 m\^0")

    trial = project / "trial.json"
    design = json.loads(original)
    slot = design["rotor"]["core"]["air_gap"]["SlottedAirGap"]["slot"]["SemiTrapezoidSlot"]
    for side_height in ("12.32 mm", 0.01232):
        slot["side_height"] = side_height
        trial.write_text(json.dumps(design), encoding="utf-8")
        check_binary(project, page, executable, trial.name, expected=blocks["shallower_slot"])
    trial.unlink()
    run(original.replace("17.25 mm", "17.25 kg"),
        error=r"SemiTrapezoidFromToothWidthRotWithoutSlopesBuilder: expected .*m\^1.*found .*kg\^1")
    run(original.replace("51.25 mm", "51.5 mm"), error="geometric_air_gap")
    # At the intersection of the two sides the bottom width vanishes.
    run(original.replace("17.25 mm", "21.566846504176514 mm"), error=r"bottom_(side_)?width")
    run(original.replace("17.25 mm", "21.57 mm"), error="bottom_width")
    source.write_text(original, encoding="utf-8")

    script = project / "sweep.py"
    script.write_text(blocks["sweep"], encoding="utf-8")
    subprocess.run([sys.executable, script.name, executable], cwd=project, check=True)
    if source.read_text(encoding="utf-8") != original:
        raise SystemExit(f"{page}: sweep modified its input")
    output = project / "sweep.csv"
    with output.open(encoding="utf-8", newline="") as file:
        header, *rows = csv.reader(file)
    if header != ["height_mm", "r_dc_uohm", "r_50_hz_uohm", "k_r"]:
        raise SystemExit(f"{page}: unexpected sweep header: {header}")
    if [float(row[0]) for row in rows] != sorted([*range(8, 23), 17.93, 22.24]):
        raise SystemExit(f"{page}: expected depths 8 to 22 mm plus 17.93 and 22.24 mm")
    by_depth = {float(row[0]): row[1:] for row in rows}
    if (by_depth[8] != ["173.65", "175.87", "1.0139"]
            or by_depth[13] != blocks["shallower_slot"].strip().split(",")
            or by_depth[17.93] != blocks["displacement"].strip().split(",")
            or by_depth[20][:2] != ["102.53", "120.23"]
            or by_depth[22.24] != ["101.49", "120.33", "1.2148"]):
        raise SystemExit(f"{page}: sweep disagrees with the illustrated results")
    for previous, current in zip(rows, rows[1:]):
        depth, dc, ac, factor = map(float, current)
        # The 50 Hz resistance levels off as the sides converge.
        if not (0 < dc < ac and dc < float(previous[1]) and factor > float(previous[3])
                and (depth > 20 or ac < float(previous[2]))):
            raise SystemExit(f"{page}: unexpected resistance trend at {current[0]} mm")
    return output.read_bytes()


def check_custom_slot(page, blocks, project, env, extension, sweep_manifest, mass_executable):
    """Follow the optional path with the slot implementation from the Slots chapter."""
    manifest = project / "Cargo.toml"
    module = project / "src/machines/fls_364_v1.rs"
    mass = project / "src/bin/mass.rs"
    standard = module.read_text(encoding="utf-8")
    export_manifest = manifest.read_text(encoding="utf-8")
    dependencies = "\n" + blocks["custom_dependencies"]
    custom = "\n".join(extension)
    for marker, attribute in (
        ("#[derive(Clone, Debug)]", "custom_derive"),
        ("impl Slot for CustomRotorSlot", "custom_registration"),
    ):
        if custom.count(marker) != 1:
            raise SystemExit(f"{page}: cannot locate {marker} in the custom slot")
        custom = custom.replace(marker, blocks[attribute] + marker)

    # The retained implementation must compile as soon as serde is enabled,
    # before adding the dependencies for the YAML examples.
    manifest.write_text(sweep_manifest + dependencies, encoding="utf-8")
    module.write_text(standard + "\n" + custom, encoding="utf-8")
    cargo(project, env, page, "build", "--bin", "displacement")

    manifest.write_text(export_manifest + dependencies, encoding="utf-8")
    cargo(project, env, page, "build", "--bin", "mass")
    alternative = standard.replace("Arc::new(rotor_slot())", "Arc::new(CustomRotorSlot)")
    module.write_text(alternative + "\n" + custom, encoding="utf-8")
    yaml = cargo(project, env, page, "run", "--bin", "export")
    if "CustomRotorSlot" not in yaml:
        raise SystemExit(f"{page}: custom slot missing from the exported machine")
    (project / "custom.yaml").write_text(yaml, encoding="utf-8")
    check_binary(project, page, mass_executable, "custom.yaml", error="CustomRotorSlot")

    mass.write_text(blocks["link_custom_slot"] + blocks["executable mass"], encoding="utf-8")
    cargo(project, env, page, "build", "--bin", "mass")
    check_binary(project, page, mass_executable, "custom.yaml", expected=blocks["masses custom.yaml"])

    # Continue the database tutorial on the path that skipped the extension.
    manifest.write_text(export_manifest, encoding="utf-8")
    module.write_text(standard, encoding="utf-8")
    mass.write_text(blocks["executable mass"], encoding="utf-8")
    cargo(project, env, page, "build", "--bin", "mass")


def check_serialization(page, content, project, env, extension):
    """Run the hand-written inputs, both exports and the shared-material example."""
    blocks = {}
    for fence in FENCE.finditer(content):
        step, args, code = fence.group("step", "args", "code")
        if step:
            key = step + args
            if key in blocks:
                raise SystemExit(f"{page}: duplicate tutorial step {key}")
            blocks[key] = INCLUDE.sub(lambda m: read_include(page, *m.groups()), code)

    manifest = project / "Cargo.toml"
    bins = project / "src/bin"
    mass_executable = Path(env["CARGO_TARGET_DIR"]) / "debug" / (
        "mass.exe" if sys.platform == "win32" else "mass"
    )

    def add_dependency(key):
        with manifest.open("a", encoding="utf-8") as file:
            file.write("\n" + blocks[key])

    base = manifest.read_text(encoding="utf-8")
    sweep_manifest = (base.partition("[dependencies]")[0] + "[dependencies]\n"
                      + blocks["serde_dependencies"])
    manifest.write_text(sweep_manifest, encoding="utf-8")
    sweep = check_sweep(page, blocks, project, env)
    add_dependency("dependency serde_yaml")
    mass = bins / "mass.rs"
    mass.write_text(blocks["executable mass"], encoding="utf-8")
    cargo(project, env, page, "build", "--bin", "mass")

    export = bins / "export.rs"
    for radius in ("0.055", "0.055 m"):
        code = blocks["executable export"]
        if radius.endswith(" m"):
            add_dependency("dependency dyn_quantity")
            code = re.sub(r"let yaml = .*?;\n", blocks["with_units"], code)
        export.write_text(code, encoding="utf-8")
        yaml = cargo(project, env, page, "run", "--bin", "export")
        if f"air_gap_radius: {radius}\n" not in yaml or yaml.count("name: Copper") != 3:
            raise SystemExit(f"{page}: unexpected export for radius {radius}")
        (project / "exported.yaml").write_text(yaml, encoding="utf-8")
        check_binary(project, page, mass_executable, "exported.yaml",
                     expected=blocks["masses exported.yaml"])

    check_custom_slot(page, blocks, project, env, extension, sweep_manifest, mass_executable)
    for name in ("fls_364_v1.yaml", "linear_spm.yaml"):
        (project / name).write_text(blocks[f"input {name}"], encoding="utf-8")
    check_binary(project, page, mass_executable, "fls_364_v1.yaml", "linear_spm.yaml",
                 expected=blocks["masses fls_364_v1.yaml linear_spm.yaml"])
    database = project / "database"
    copper = database / "Material/Copper.yaml"
    copper.parent.mkdir(parents=True)
    copper.write_text(blocks["copper_entry"], encoding="utf-8")
    machines = database / "Machine"
    machines.mkdir()
    for name, filename in (
        ("FLS-364 V1", "fls_364_v1.yaml"),
        ("Linear SPM", "linear_spm.yaml"),
    ):
        description = (project / filename).read_text(encoding="utf-8")
        linked, count = re.subn(r"(name: Copper\n) +mass_density:.*?\n +slope:.*?\n",
                                r"\1", description, flags=re.DOTALL)
        if count != 1:
            raise SystemExit(f"{page}: expected one copper definition in {filename}")
        linked = re.sub(r"^( +)conductor_material: \*copper$", r"\1conductor_material:\n\1  name: Copper",
                        linked.replace(" &copper", ""), flags=re.MULTILINE)
        entry = machines / f"{name}.yaml"
        entry.write_text("Machine:\n" + indent(linked, "  "), encoding="utf-8")
    add_dependency("dependency serde_mosaic")
    (bins / "catalogue.rs").write_text(blocks["executable catalogue"], encoding="utf-8")
    result = cargo(project, env, page, "run", "--bin", "catalogue")
    if result != blocks["output"]:
        raise SystemExit(f"{page}: unexpected database masses:\n{result}")

    return sweep


def generate_figures(examples, destination, tutorial_figures):
    with TemporaryDirectory() as temporary:
        # The Rust plotter draws the actual results of the reader's Python sweep.
        (Path(temporary) / "sweep.csv").write_bytes(tutorial_figures["sweep.csv"])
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
        for name in ("slot_profiles.svg", "slot_sweep.svg"):
            if not (Path(temporary) / name).is_file():
                raise SystemExit(f"Missing rotor slot sweep figure: {name}")
        # Publish the actual cross sections produced by the reader's program.
        for name, data in tutorial_figures.items():
            if name.endswith(".svg"):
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
