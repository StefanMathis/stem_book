# More machine descriptions

The [FLS-364 V1](machine_description.md) combines a squirrel cage and
interior permanent magnets in the same rotor. Our next two examples
use one or the other: a rotary asynchronous motor with a squirrel cage
and a linear synchronous motor with permanent magnets.

## Asynchronous motor: HEFIE2 112L-4

The HEFIE2 112L-4 is a four-pole asynchronous motor. Like the FLS-364 V1,
it has a distributed stator winding in 36 slots and a rotor cage with
28 bars. It has no permanent magnets.

In the [HEFIE2 112L-4 database entry][hefie2], compare the rotor slots
with those of the FLS-364 V1. The bars extend much deeper into the rotor
core, where the FLS-364 V1 accommodates its magnets.

<!-- Construction example: slotted rotor core without flux barriers and a cast aluminium cage. -->

## Linear SPM motor

NOTE: We should showcase a non-slotted stator with an air gap winding here
(but continue with the 12/10 DL tooth coil).

Our second example is a linear synchronous motor with surface-mounted
permanent magnets (SPM). The stator has a double-layer tooth-coil winding
in twelve rectangular slots. The moving part, called the *rotor* in stem,
carries two block magnets side by side at each of its ten poles.

![Linear motor with a slotted stator, two sleeves facing across the air gap and ten pairs of surface magnets on a smooth rotor core](img/generated/linear_spm.svg)

We'll adapt the [linear example in `stem_machine`][linear-example]
and read the materials from the
[companion database](serialization_and_deserialization.md#reusing-materials).
For this example, we'll assume that both cores have an axial length of
20 mm and that each assembly has a 2 mm thick sleeve made of glass-fibre
reinforced polymer (GFRP).

```rust
{{#include ../book_examples/src/machines/linear_spm.rs:linear_spm}}
```

Run the example from the book repository:

```console
cargo run --locked --manifest-path book_examples/Cargo.toml --example linear_spm
```

Unlike `RotMachine::new`, [`LinMachine::new`][lin-machine] takes the
geometric air gap as an argument. Here, the 2 mm clearance lies between
the sleeves. From one core to the other we cross a 2 mm sleeve, 2 mm of
air, another 2 mm sleeve and 5 mm of magnet material. This gives a
[core air gap](machine_description/machine.md#three-air-gap-widths) of 11 mm.

The [same motor in YAML][linear-yaml] is stored under `LinMachine`
rather than `RotMachine`. Look for `surface_magnet_assembly` alongside
`rotor.core`: the magnets belong to the assembly, so the core itself
needs no [flux barriers](machine_description/flux_barriers.md).

[hefie2]: https://docs.rs/crate/stem_machine/0.1.2/source/stem_test_database/src/RotMachine/HEFIE2%20112L-4.yaml
[linear-example]: https://docs.rs/stem_machine/0.1.2/stem_machine/#defining-electrical-machines
[lin-machine]: https://docs.rs/stem_machine/0.1.2/stem_machine/machine/struct.LinMachine.html#method.new
[linear-yaml]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/database/LinMachine/Linear%20SPM.yaml
