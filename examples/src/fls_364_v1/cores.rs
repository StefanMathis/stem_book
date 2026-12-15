use std::sync::Arc;

use stem_machine::prelude::*;

use super::{POLE_PAIRS, ROTOR_SLOTS, STATOR_SLOTS};
use super::{flux_barriers::rotor_flux_barrier, slots::*};

// ANCHOR: stator_core
pub fn stator_core(steel: Arc<Material>) -> RotCore {
    let mm = Length::new::<millimeter>;
    RotCore::new(RotCoreBuilder {
        air_gap_radius: mm(55.0),
        yoke_radius: mm(85.0),
        axial_length: mm(165.0),
        axial_coil_overhang: mm(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: steel,
        pole_pairs: POLE_PAIRS,
        air_gap: Box::new(SlottedAirGap::new(
            STATOR_SLOTS,
            false,
            CarterFactorModel::Bin12,
            Arc::new(stator_slot()),
        )),
        flux_barrier: None,
    })
    .expect("valid stator core")
}
// ANCHOR_END: stator_core

// ANCHOR: rotor_core
pub fn rotor_core(steel: Arc<Material>, ferrite: Arc<Material>) -> RotCore {
    let mm = Length::new::<millimeter>;
    RotCore::new(RotCoreBuilder {
        air_gap_radius: mm(54.4),
        yoke_radius: mm(19.0),
        axial_length: mm(165.0),
        axial_coil_overhang: mm(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: steel,
        pole_pairs: POLE_PAIRS,
        air_gap: Box::new(SlottedAirGap::new(
            ROTOR_SLOTS,
            false,
            CarterFactorModel::Bin12,
            Arc::new(rotor_slot()),
        )),
        flux_barrier: Some(Box::new(rotor_flux_barrier(ferrite))),
    })
    .expect("valid rotor core")
}
// ANCHOR_END: rotor_core
