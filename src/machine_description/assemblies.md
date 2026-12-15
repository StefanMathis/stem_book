# Stator and rotor assemblies

An assembly describes one side of the machine's air gap. `RotAssembly::new`
combines a rotary core with an optional winding, surface magnet assembly
and sleeve. Here each core gets a winding; both assemblies have `None`
for surface magnets and sleeves. The rotor's interior magnets are already
part of its core. The stator and rotor share the electrical-steel and
copper definitions created in [Materials](materials.md).

The stator drawing colours the winding zones by phase. The rotor drawing
shows the cage winding zones and the interior magnets seated in the flux barriers.

| Stator assembly | Rotor assembly |
| --- | --- |
| ![Stator assembly with colour-coded winding zones](../img/generated/stator_assembly.svg) | ![Rotor assembly with cage winding zones near the air gap and interior magnet pairs](../img/generated/rotor_assembly.svg) |

```rust
{{#include ../../examples/src/fls_364_v1/assemblies.rs:assemblies}}
```

## Compatibility and inspection

Within an assembly the winding and its slotted core must agree on the
slot count and pole-pair count. Combining the 28-slot cage with the
36-slot stator core therefore fails even though both specify two pole
pairs. The constructor also checks component geometry for collisions.

```rust
{{#include ../../examples/tests/fls_364_v1.rs:wrong_slot_count}}
```

A valid assembly still needs engineering checks. For example, a
cross-section calculation does not prove that the conductors can be
inserted through the slot opening by the chosen manufacturing process.
Likewise, assembling one side alone does not establish the clearance to
the other side. By default, its core and effective air gap values are
infinite until it is put into a machine; finite standalone values can
be supplied through `AssemblyConfig` when needed.

## Inspect slot fill

In this single-layer stator the conductor fill factor divides the total
**bare conductor area** in a slot by the slot's winding area. The overall
fill factor uses conductor **plus insulation** area in the numerator, with
the same denominator. These are geometric area ratios, not estimates of
the exact packing.

For stator slot index `0` (the first slot), the ratios are approximately
43.4% and 57.4%. The difference comes from the insulation around the
round strands. The narrow slot opening is excluded from the winding
area in this layout.

```rust
{{#include ../../examples/tests/fls_364_v1.rs:stator_fill_factors}}
```

The assembled rotor is also ready for inspection: the cage winding zones
sit at the slot locations and the magnet pairs sit in the V-shaped cavities.
The [next page](machine.md) brings both assemblies into a single machine
and sets the air gaps used in its calculations.
