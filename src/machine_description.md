# Machine description

This chapter builds a machine description from the dimensions, material data
and winding specification of a real motor. The running example is the
FLS-364 V1, a line-start permanent-magnet motor described in the
[PhD thesis of the author](https://kluedo.ub.rptu.de/frontdoor/index/index/docId/8192).
It has a three-phase distributed stator winding in 36 slots, a 28-bar rotor
cage, and a V-shaped pair of interior ferrite magnets at each of its four
poles. The cage produces induction torque during run-up; in synchronous
operation, the rotor field is provided by the permanent magnets. Here we
describe the components that make both modes possible.

![Cross section of the FLS-364 V1 showing the distributed stator winding, rotor cage and V-shaped pairs of interior magnets](img/generated/fls_364_v1.svg)

## Getting started

Run the finished example first. From the root of the
[book repository](https://github.com/StefanMathis/stem_book), with Rust and
Cargo installed:

```console
cargo run --locked --manifest-path examples/Cargo.toml --example fls_364_v1
```

The program reports a geometric air gap of **0.600 mm** and a stator phase
resistance of **1.0157 Ω at 20 °C**, rising to **1.4148 Ω at 120 °C**. The air
gap follows from the stator and rotor radii. The resistance depends on the
conductor geometry, the winding layout and the temperature supplied when
evaluating it. Both results come from the same machine description.

The [companion crate](https://github.com/StefanMathis/stem_book/tree/main/examples)
uses the published [`stem_machine` 0.1.1](https://docs.rs/stem_machine/0.1.1).
Its [prelude](https://docs.rs/stem_machine/0.1.1/stem_machine/prelude/) brings
the component types, units and extension traits used below into scope.
`fls_364_v1::build()` is the companion crate's builder for this particular
motor. The following sections show what goes into it.

```rust
{{#include ../examples/examples/fls_364_v1.rs:quick_start}}
```

## Anatomy of the example

The top-level type is a [`RotMachine`][rot-machine]. It combines two
[`RotAssembly`][rot-assembly] values, one for the stator and one for the rotor.
Each has a magnetic core. In this motor both assemblies also have a winding,
though their roles and construction differ:

| Assembly | Core | Winding |
| --- | --- | --- |
| Stator | Outer core with slots opening towards the bore | Distributed winding with stranded wire |
| Rotor | Slotted inner core with V-shaped flux barriers and interior magnets | Squirrel cage with rectangular bars and end rings |

A slot profile belongs to the core and describes the space available to the
winding. The winding describes how the conductors are arranged and connected.
The rotor's interior magnets belong to its core description through the flux
barrier; surface-mounted magnets, where present, are added at assembly level.

We start with the [materials](machine_description/materials.md) shared by
several components. Next we define the [slots](machine_description/slots.md)
and [flux barriers](machine_description/flux_barriers.md) and place them in
the [magnetic cores](machine_description/cores.md). In parallel, the
[wires](machine_description/wires.md) become the conductors of the
[windings](machine_description/windings.md). At the
[assembly](machine_description/assemblies.md) step, each winding must match
the slot and pole-pair counts of its core. When
[combining the stator and rotor](machine_description/machine.md), their
slot counts may differ, but their pole-pair counts must agree and there
must be positive clearance between them.

Once the machine is assembled, we can inspect its cross section and check
properties such as air gaps, phase resistance, mass and rotor inertia. The
[serialization chapter](serialization_and_deserialization.md) then shows how
to store the description and reuse it in another program.

[rot-machine]: https://docs.rs/stem_machine/0.1.1/stem_machine/machine/struct.RotMachine.html
[rot-assembly]: https://docs.rs/stem_machine/0.1.1/stem_machine/assembly/struct.RotAssembly.html
