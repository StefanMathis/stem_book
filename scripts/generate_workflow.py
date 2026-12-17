"""Compose the introduction from the MEAS-Servo SVGs and CSVs in a plot directory."""

import argparse
import csv
import math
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
      <text x="595" y="518">Slot leakage inductance: {leakage:.2f} mH</text>
    </g>"""


def mtpa():
    # Ideal non-salient PM motor, constant flux: T ∝ I sin(angle from d).
    # The 90° line is the envelope. No MEAS-Servo torque data are implied.
    lines = []
    for angle in (30, 50, 90):
        y = 720 - 104 * math.sin(math.radians(angle))
        style = (f'stroke="{COPPER}" stroke-width="4"' if angle == 90
                 else 'stroke="#66879c" stroke-width="2.5" stroke-dasharray="6 4"')
        lines.append(f'<path d="M476 720L688 {y:.2f}" {style}/>')
        lines.append(f'<text x="719" y="{y+5:.2f}">{angle}°</text>')
    return f"""
    <g>
      <path class="axis" d="M476 605V720H734"/>
      <text transform="translate(453 664) rotate(-90)">Torque</text>
      {''.join(lines)}
      <text x="603" y="744">Current magnitude</text>
      <text x="595" y="773" class="note">Schematic · angle from the d-axis</text>
    </g>"""


def fem():
    """Two schematic views of the rotor core, without computed stress values."""
    # Use one sector repeatedly so both views share the same triangulation.
    step = math.tau / 30
    edges = []
    for r in (22, 32, 42, 52, 62):
        end = f"{r * math.cos(step):.2f} {r * math.sin(step):.2f}"
        edges.append(f"M{r} 0L{end}")
        if r < 62:
            edges.append(f"M{r} 0H{r+10}L{end}")
    mesh = "".join(
        f'<use xlink:href="#sector" transform="rotate({i * 12})"/>' for i in range(30)
    )
    return f"""
    <defs>
      <path id="sector" d="{' '.join(edges)}" fill="none"/>
      <g id="mesh">{mesh}</g>
      <radialGradient id="stress">
        <stop offset="35%" stop-color="#c44035"/>
        <stop offset="50%" stop-color="#ef9440"/>
        <stop offset="66%" stop-color="#f4d96c"/>
        <stop offset="82%" stop-color="#49b4ad"/>
        <stop offset="100%" stop-color="#245a99"/>
      </radialGradient>
    </defs>
    <g transform="translate(196 955)">
      <circle r="62" fill="#e4edf2"/>
      <use xlink:href="#mesh" stroke="#416482" stroke-width="0.95"/>
      <circle r="22" fill="white" stroke="#416482"/>
    </g>
    <g transform="translate(595 955)">
      <circle r="62" fill="url(#stress)"/>
      <use xlink:href="#mesh" stroke="{NAVY}" stroke-width="0.6" opacity="0.4"/>
      <circle r="22" fill="white"/>
    </g>"""


def generate(directory):
    svg = f"""<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"
    viewBox="0 0 800 1050" width="800" height="1050" role="img" aria-labelledby="title description">
  <title id="title">From winding to motor: MEAS-Servo</title>
  <desc id="description">Phase 1 winding factors, resistance and slot leakage inductance
  are calculated with stem. The MTPA and external mechanical FEM examples are schematic.</desc>
  <style>
    text {{ font: 17px sans-serif; fill: {NAVY}; text-anchor: middle }}
    .heading {{ font-size: 23px; font-weight: bold }}
    .note {{ fill: #476174; font-size: 16px }}
    .axis {{ fill: none; stroke: #637f91; stroke-width: 1.6 }}
    .grid {{ fill: none; stroke: #cddae2; stroke-width: 1.2 }}
    .arrow {{ fill: none; stroke: {COPPER}; stroke-width: 3; marker-end: url(#tip) }}
  </style>
  <defs>
    <marker id="tip" markerWidth="5" markerHeight="5" refX="4.8" refY="2.5" orient="auto">
      <path d="M0 0L5 2.5L0 5L1 2.5Z" fill="{COPPER}"/>
    </marker>
  </defs>
  <rect width="800" height="1050" fill="white"/>
  <path d="M40 37H14V804H182 M210 804H786V37H179" fill="none" stroke="{NAVY}" stroke-width="2.5"/>
  {embed(ET.fromstring(logo(True)), 50, 14, 120, 46)}
  <text x="595" y="87" class="heading">Phase 1 winding factor</text>
  <text x="196" y="87" class="heading">Tooth coil winding</text>
  {component(directory, 'winding', 24, 106, 344, 116)}
  <path class="arrow" d="M363 162H412"/>
  {winding_factors(directory)}
  <path class="arrow" d="M196 226V275"/>
  <text x="276" y="256">+ stator core</text>
  <text x="196" y="304" class="heading">Stator</text>
  {component(directory, 'stator', 94, 312, 204, 204)}
  <path class="arrow" d="M312 413H417"/>
  <text x="595" y="304" class="heading">Phase resistance (Ω)</text>
  {stator_properties(directory)}
  <path class="arrow" d="M196 520V557"/>
  <text x="248" y="545">+ rotor</text>
  <text x="196" y="585" class="heading">MEAS-Servo</text>
  {component(directory, 'motor', 94, 590, 204, 204)}
  <path class="arrow" d="M312 688H417"/>
  <text x="595" y="585" class="heading">MTPA characteristic</text>
  {mtpa()}
  <path class="arrow" d="M196 790V842"/>
  <text x="328" y="833">Geometry and materials</text>
  <text x="196" y="875" class="heading">External FEM solver</text>
  <text x="595" y="875" class="heading">Rotor stresses</text>
  {fem()}
  <path class="arrow" d="M289 955H502"/>
  <text x="395" y="940" class="note">Schematic</text>
</svg>
"""
    (directory / "meas_servo_workflow.svg").write_text(svg, encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="output directory of the Rust plot example")
    generate(parser.parse_args().directory)
