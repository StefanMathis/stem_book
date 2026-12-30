import csv
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

# The first command-line argument is the path to the Rust executable.
executable = sys.argv[1]

# Read the machine description once, before the sweep.
motor = json.loads(Path("asm112.json").read_text(encoding="utf-8"))
air_gap = motor["rotor"]["core"]["air_gap"]["SlottedAirGap"]

# This is a reference to the slot dictionary inside motor, not a copy.
# Changing slot["side_height"] updates motor too.
slot = air_gap["slot"]["SemiTrapezoidSlot"]

with TemporaryDirectory() as directory, open("sweep.csv", "w", newline="") as file:
    trial = Path(directory) / "trial.json"
    rows = csv.writer(file, lineterminator="\n")
    rows.writerow(["height_mm", "r_dc_uohm", "r_50_hz_uohm", "k_r"])

    for depth in [*range(8, 18), 17.93, *range(18, 23), 22.24]:
        # The slot depth includes the 0.68 mm opening.
        slot["side_height"] = f"{depth - 0.68:.2f} mm"
        # Write each design to a temporary file, leaving asm112.json intact.
        trial.write_text(json.dumps(motor), encoding="utf-8")

        # Pass the path to trial.json to the Rust executable. With text=True,
        # check_output returns its standard output as a string. A non-zero
        # exit status raises an exception and stops the sweep.
        result = subprocess.check_output([executable, trial], text=True)

        # Record the three comma-separated results alongside the slot depth.
        dc, ac, k_r = result.strip().split(",")
        rows.writerow([depth, dc, ac, k_r])
