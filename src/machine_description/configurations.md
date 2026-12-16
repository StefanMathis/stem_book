# Other machine configurations

The FLS-364 V1 is one combination of geometry, windings and magnets.
For a different design, first choose the geometry on each side of the
air gap, then add the components that are actually present.

## Change the geometry or components

In an external-rotor machine the **stator** is the inner assembly and the
**rotor** is the outer assembly. Their radii still have to provide positive
clearance between the facing surfaces. The constructor arguments still
follow the electrical and mechanical roles: stator first, rotor second.

A linear machine uses `LinCore`, `LinAssembly` and `LinMachine`. Its
air-gap surfaces extend along the direction of motion rather than around
an axis. Pass the desired geometric clearance to `LinMachine::new`
explicitly instead of deriving it from radii. The moving assembly is
called the rotor in the API for both rotary and linear machines.

Depending on your design, a tooth-coil winding can replace a distributed
winding. A core may have a smooth air-gap surface (`PlainAirGap`), an
assembly may have no winding, and surface magnets and a sleeve can be
added where the design calls for them. A sleeve that faces the gap takes
up clearance, so distinguish the assembly surfaces from the core surfaces
when specifying dimensions. The
[linear example in `stem_machine`](https://docs.rs/stem_machine/0.1.1/stem_machine/#defining-electrical-machines)
combines these choices in a complete runnable machine.

## Inspect machines through a common interface

If you know the geometry at compile time, work directly with `RotMachine`
or `LinMachine`. If your program chooses the geometry at runtime, `Machine`
can hold either one. `MachineExt` exposes common queries such as `stator`;
the returned `AssemblyRef` borrows either kind of assembly, and `AssemblyExt`
lets you inspect it without first matching on the geometry.

**Optional experiment:** Replace only `main` to query the FLS-364 V1
through this interface. `cargo run` reports the same 36 stator slots.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:machine_enum}}
```

Keep the concrete type or match the enum when you need a geometry-specific
operation, such as the rotary moment of inertia. Next, we will
[save and reload](../serialization_and_deserialization.md) the FLS-364 V1
description.
