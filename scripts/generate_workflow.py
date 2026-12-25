"""Compose the introduction from the MEAS-Servo SVGs and CSVs in a plot directory."""

import argparse
import csv
import math
import shlex
from pathlib import Path
from xml.etree import ElementTree as ET

from generate_logo import COPPER, NAVY, logo


ET.register_namespace("", "http://www.w3.org/2000/svg")
ET.register_namespace("xlink", "http://www.w3.org/1999/xlink")


def embed(svg, x, y, width, height):
    """Keep Cairo's viewBox and paths, including local glyph and clip references."""
    svg.attrib.update(x=str(x), y=str(y), width=str(width), height=str(height))
    return ET.tostring(svg, encoding="unicode")


def component(directory, name, x, y, width, height):
    svg = ET.parse(directory / f"meas_servo_{name}.svg").getroot()
    # Cairo versions can reuse IDs between documents (e.g. surface1).
    for element in svg.iter():
        for key, value in element.items():
            if key == "id":
                element.set(key, f"{name}-{value}")
            elif key.endswith("href") and value.startswith("#"):
                element.set(key, f"#{name}-{value[1:]}")
            elif "url(#" in value:
                element.set(key, value.replace("url(#", f"url(#{name}-"))
    return embed(svg, x, y, width, height)


def winding_factors(directory):
    with (directory / "meas_servo_factors.csv").open(newline="") as source:
        rows = list(csv.DictReader(source))
    bars = []
    for row in rows:
        order = int(row["mechanical_order"])
        x = 468 + 22 * order
        height = 88 * float(row["winding_factor"])
        # Five pole pairs: mechanical order 5 is the working harmonic.
        colour = COPPER if order == 5 else "#356787"
        bars.append(f"""
        <rect x="{x-12}" y="{202-height:.2f}" width="24" height="{height:.2f}" fill="{colour}"/>
        <text x="{x}" y="224">{order}</text>""")
    return f"""
    <g>
      <path class="grid" d="M468 114H732 M468 158H732"/>
      <path class="axis" d="M468 114V202H732"/>
      <text x="446" y="120">1</text>
      <text x="446" y="164">0.5</text>
      <text x="446" y="208">0</text>
      {''.join(bars)}
      <text x="600" y="248">Mechanical order</text>
    </g>"""


def stator_properties(directory):
    with (directory / "meas_servo_stator.csv").open(newline="") as source:
        rows = list(csv.DictReader(source))
    points = []
    ticks = []
    for row in rows:
        t = int(row["temperature_celsius"])
        x = 476 + (t - 20) * 2.5
        y = 432 - (float(row["resistance_ohm"]) - 0.6) * 340
        points.append(f"{x:g},{y:.2f}")
        ticks.append(f'<circle cx="{x:g}" cy="{y:.2f}" r="4.5" fill="{COPPER}"/>')
        ticks.append(f'<text x="{x:g}" y="455">{t}</text>')
    leakage = float(rows[0]["slot_leakage_mh"])
    return f"""
    <g>
      <path class="grid" d="M476 330H726 M476 364H726 M476 398H726"/>
      <path class="axis" d="M476 330V432H726"/>
      <text x="450" y="336">0.9</text>
      <text x="450" y="370">0.8</text>
      <text x="450" y="404">0.7</text>
      <text x="450" y="438">0.6</text>
      <polyline points="{' '.join(points)}" fill="none" stroke="{COPPER}" stroke-width="3"/>
      {''.join(ticks)}
      <text x="600" y="480">Winding temperature (°C)</text>
    </g>"""


def continuous_duty():
    """Illustrate the coupled workflow, without implying MEAS-Servo simulation data."""
    return f"""
    <g>
      <text x="405" y="585" class="heading" textLength="205" lengthAdjust="spacingAndGlyphs">Coupled simulation</text>
      <path class="arrow" d="M298 688H321"/>
      <rect x="312" y="608" width="186" height="49" rx="7" fill="#e6eff5"/>
      <text x="405" y="628">Electromagnetic</text>
      <text x="405" y="648">model</text>
      <rect x="312" y="724" width="186" height="42" rx="7" fill="#faece3"/>
      <text x="405" y="751">Thermal model</text>
      <path class="arrow" d="M341 657V717"/>
      <text x="382" y="683" style="fill:#97481f">Losses</text>
      <path class="arrow feedback" d="M477 724V664"/>
      <text x="409" y="710" style="fill:#356787">Temperatures</text>
      <path class="arrow" d="M490 688H518"/>
    </g>
    <g>
      <text x="650" y="585" class="heading" textLength="205" lengthAdjust="spacingAndGlyphs">S1 continuous duty</text>
      <path class="axis" d="M562 610V723H753"/>
      <text transform="translate(546 667) rotate(-90)">Torque</text>
      <path d="M563 626 C599 626 620 628 642 633 C668 639 686 676 748 693"
            fill="none" stroke="{COPPER}" stroke-width="4"/>
      <text x="657" y="746">Speed</text>
    </g>"""


def stress_gradient(inner, outer):
    """Plane stress in a thin, uniform, isotropic rotating disc with free edges."""
    nu = 0.30  # Illustrative Poisson's ratio.

    def von_mises(r):
        # The common factor density * angular_speed² / 8 cancels on normalisation.
        base = (3 + nu) * (inner**2 + outer**2)
        bore = (3 + nu) * (inner * outer / r)**2
        radial = base - bore - (3 + nu) * r**2
        hoop = base + bore - (1 + 3 * nu) * r**2
        return math.sqrt(radial**2 - radial * hoop + hoop**2)

    # Sample once per drawing unit. Map the actual stress range to blue–red.
    values = [von_mises(r) for r in range(inner, outer + 1)]
    low, high = min(values), max(values)
    palette = [(36, 90, 153), (73, 180, 173), (244, 217, 108), (239, 148, 64), (196, 64, 53)]
    stops = []
    for r, value in enumerate(values, start=inner):
        position = (value - low) / (high - low) * (len(palette) - 1)
        i = min(int(position), len(palette) - 2)
        colour = "".join(
            f"{round(a + (b - a) * (position - i)):02x}"
            for a, b in zip(palette[i], palette[i + 1])
        )
        stops.append(f'<stop offset="{r / outer:.6f}" stop-color="#{colour}"/>')
    return "\n        ".join(stops)


def fem():
    """Illustrate an external FEM workflow with an analytical stress field."""
    inner, outer = 22, 62
    # Use one sector repeatedly so both views share the same triangulation.
    step = math.tau / 30
    edges = []
    for r in range(inner, outer + 1, 10):
        end = f"{r * math.cos(step):.2f} {r * math.sin(step):.2f}"
        edges.append(f"M{r} 0L{end}")
        if r < outer:
            edges.append(f"M{r} 0H{r+10}L{end}")
    mesh = "".join(
        f'<use xlink:href="#sector" transform="rotate({i * 12})"/>' for i in range(30)
    )
    return f"""
    <defs>
      <path id="sector" d="{' '.join(edges)}" fill="none"/>
      <g id="mesh">{mesh}</g>
      <radialGradient id="stress">
        {stress_gradient(inner, outer)}
      </radialGradient>
    </defs>
    <g transform="translate(196 955)">
      <circle r="{outer}" fill="#e4edf2"/>
      <use xlink:href="#mesh" stroke="#416482" stroke-width="0.95"/>
      <circle r="{inner}" fill="white" stroke="#416482"/>
    </g>
    <g transform="translate(595 955)">
      <circle r="{outer}" fill="url(#stress)"/>
      <use xlink:href="#mesh" stroke="{NAVY}" stroke-width="0.6" opacity="0.4"/>
      <circle r="{inner}" fill="white"/>
    </g>"""


def generate(directory):
    svg = f"""<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"
    viewBox="0 0 800 1050" width="800" height="1050" role="img" aria-labelledby="title description">
  <title id="title">From winding to motor: MEAS-Servo</title>
  <desc id="description">Phase 1 winding factors, resistance and slot leakage inductance
  are calculated with stem. In a coupled stem simulation, the electromagnetic model
  supplies losses to the thermal model, which returns temperatures. The continuous
  torque–speed curve (S1) is schematic. The external FEM example illustrates
  analytical von Mises stress in a rotating annular disc, highest at the bore.</desc>
  <style>
    text {{ font: 17px sans-serif; fill: {NAVY}; text-anchor: middle }}
    .step {{ text-anchor: start }}
    .heading {{ font-size: 23px; font-weight: bold }}
    .note {{ fill: #476174; font-size: 16px }}
    .axis {{ fill: none; stroke: #637f91; stroke-width: 1.6 }}
    .grid {{ fill: none; stroke: #cddae2; stroke-width: 1.2 }}
    .arrow {{ fill: none; stroke: {COPPER}; stroke-width: 3; marker-end: url(#tip) }}
    .feedback {{ stroke: #356787; marker-end: url(#feedback) }}
  </style>
  <defs>
    <!-- At stroke width 3 the tip extends 6.6 units beyond the stem. -->
    <marker id="tip" markerWidth="5" markerHeight="5" refX="2.8" refY="2.5" orient="auto">
      <path d="M0 0L5 2.5L0 5L1 2.5Z" fill="{COPPER}"/>
    </marker>
    <marker id="feedback" markerWidth="5" markerHeight="5" refX="2.8" refY="2.5" orient="auto">
      <path d="M0 0L5 2.5L0 5L1 2.5Z" fill="#356787"/>
    </marker>
  </defs>
  <rect width="800" height="1050" fill="white"/>
  <path d="M40 37H14V804H182 M210 804H786V37H179" fill="none" stroke="{NAVY}" stroke-width="2.5"/>
  {embed(ET.fromstring(logo(True)), 50, 14, 120, 46)}
  <text x="595" y="87" class="heading">Phase 1 winding factor</text>
  <text x="196" y="87" class="heading">Tooth coil winding</text>
  {component(directory, 'winding', 24, 106, 344, 116)}
  <path class="arrow" d="M363 162H406"/>
  {winding_factors(directory)}
  <path class="arrow" d="M196 226V269"/>
  <text class="step" x="218" y="256">+ Stator core</text>
  <text x="196" y="304" class="heading">Stator</text>
  {component(directory, 'stator', 94, 312, 204, 204)}
  <path class="arrow" d="M312 413H411"/>
  <text x="595" y="304" class="heading">Phase resistance (Ω)</text>
  {stator_properties(directory)}
  <path class="arrow" d="M196 520V551"/>
  <text class="step" x="218" y="545">+ Rotor</text>
  <text x="196" y="585" class="heading">Machine</text>
  {component(directory, 'motor', 94, 590, 204, 204)}
  {continuous_duty()}
  <path class="arrow" d="M196 790V836"/>
  <text class="step" x="218" y="833">Export of geometry and materials</text>
  <text x="196" y="875" class="heading">External FEM solver</text>
  <text x="595" y="875" class="heading">Von Mises stress</text>
  {fem()}
  <path class="arrow" d="M289 955H496"/>
</svg>
"""
    (directory / "meas_servo_workflow.svg").write_text(svg, encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="directory containing the MEAS-Servo SVGs and CSVs")
    directory = parser.parse_args().directory
    try:
        generate(directory)
    except FileNotFoundError as error:
        parser.error(
            f"missing workflow input: {error.filename}\n"
            "Generate the inputs from the repository root, then rerun this script:\n"
            "  cargo run --locked --manifest-path book_examples/Cargo.toml "
            f"--features plot --example plot -- {shlex.quote(str(directory))}"
        )
