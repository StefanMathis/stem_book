use std::num::NonZeroU16;
use std::sync::Arc;

use stem_machine::prelude::*;

use super::wires::{rotor_bar, stator_wire};
use super::{POLE_PAIRS, ROTOR_SLOTS, STATOR_SLOTS};

// ANCHOR: stator_winding
pub fn stator_winding(copper: Arc<Material>) -> DistributedWinding {
    DistributedWinding::new(DistributedBuilder {
        slots: STATOR_SLOTS,
        pole_pairs: POLE_PAIRS,
        phases: NonZeroU16::new(3).unwrap(),
        layers: NonZeroU16::MIN,
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: 30.try_into().unwrap(),
        parallel_paths: NonZeroU16::MIN,
        connection: Connection::Star,
        end_winding_leakage_coefficient: 0.25,
        wire: Arc::new(stator_wire(copper)),
        end_winding_half_turn_length_override: None,
        coil_throw_reduction: 0,
        zone_shift: 0,
        concentric_coils: false,
    })
    .expect("valid distributed winding")
}
// ANCHOR_END: stator_winding

// ANCHOR: rotor_winding
pub fn rotor_winding(copper: Arc<Material>) -> SquirrelCageWinding {
    let mm = Length::new::<millimeter>;
    SquirrelCageWinding::new(SquirrelCageBuilder {
        slots: ROTOR_SLOTS,
        pole_pairs: POLE_PAIRS,
        end_winding_leakage_coefficient: 0.35,
        wire: Arc::new(rotor_bar(copper)),
        end_ring_width: mm(11.0),
        end_ring_height: mm(11.2),
        consider_current_displacement: true,
    })
    .expect("valid cage winding")
}
// ANCHOR_END: rotor_winding
