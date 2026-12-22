# More machine descriptions

The FLS-364 V1 combines a squirrel cage and interior permanent magnets in
the same rotor. Let's look at two more machines from the database, each
with just one of these two ways of producing a rotor field. We'll focus on
what changes compared with the [FLS-364 V1](machine_description.md).

## MEAS-Servo

The motor shown in the [introduction](introduction.md) is the MEAS-Servo,
a ten-pole synchronous motor with surface-mounted permanent magnets (SPM).
Its stator has a tooth-coil winding in twelve slots.

In the [MEAS-Servo database entry][meas], look at `rotor.surface_magnet_assembly`.
This is where we specify the block magnets and their arrangement on the
rotor surface. The rotor core needs no [flux barriers](machine_description/flux_barriers.md),
and the rotor has no winding.

<!-- Construction example: tooth-coil stator winding and surface magnets on the rotor assembly. -->

## HEFIE2 112L-4

The HEFIE2 112L-4 is a four-pole asynchronous motor. Like the FLS-364 V1,
it has a distributed stator winding in 36 slots and a rotor cage with
28 bars. It has no permanent magnets.

In the [HEFIE2 112L-4 database entry][hefie2], compare the rotor slots
with those of the FLS-364 V1. The bars extend much deeper into the rotor
core, where the FLS-364 V1 accommodates its magnets.

<!-- Construction example: slotted rotor core without flux barriers and a cast aluminium cage. -->

[meas]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/database/RotMachine/MEAS-Servo.yaml
[hefie2]: https://docs.rs/crate/stem_machine/0.1.2/source/stem_test_database/src/RotMachine/HEFIE2%20112L-4.yaml
