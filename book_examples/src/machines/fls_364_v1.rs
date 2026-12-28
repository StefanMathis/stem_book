//! FLS-364 V1 geometry and winding data adapted from the `stem_machine` example.
//! See Stefan Mathis, *Permanentmagneterregte Line-Start-Antriebe in Ferrittechnik*,
//! 2019, <https://kluedo.ub.rptu.de/frontdoor/index/index/docId/8192>.

pub mod custom_slot;

// ANCHOR: material_imports
use crate::materials::{IRON_FILL_FACTOR, copper, m270_50a, nmf_12j};
// ANCHOR_END: material_imports

// ANCHOR: setup
use std::{
    f64::consts::FRAC_PI_2,
    num::{NonZeroU16, NonZeroUsize},
    sync::Arc,
};

use stem_machine::prelude::*;

const POLE_PAIRS: NonZeroU16 = NonZeroU16::new(2).expect("compile-time error if 0");
const STATOR_SLOTS: NonZeroU16 = NonZeroU16::new(36).expect("compile-time error if 0");
const ROTOR_SLOTS: NonZeroU16 = NonZeroU16::new(28).expect("compile-time error if 0");
// ANCHOR_END: setup

// ANCHOR: stator_slot
pub fn stator_slot() -> SemiTrapezoidSlot {
    let mm = Length::new::<millimeter>;
    SemiTrapezoidWithoutSlopesBuilder {
        opening_width: mm(2.0),
        opening_height: mm(0.75),
        consider_tooth_tip_leakage: true,
        top_radius: mm(1.0),
        opening_radius: mm(0.0),
        bottom_radius: mm(0.5),
        bottom_width: mm(9.21),
        height: mm(17.75),
        slot_angle: 10.0_f64.to_radians(),
    }
    .try_into()
    .expect("valid stator slot")
}
// ANCHOR_END: stator_slot

// ANCHOR: rotor_slot
pub fn rotor_slot() -> SemiTrapezoidSlot {
    let mm = Length::new::<millimeter>;
    SemiTrapezoidWidthsAndHeightsBuilder {
        opening_width: mm(1.5),
        opening_height: mm(0.75),
        consider_tooth_tip_leakage: true,
        top_radius: mm(0.0),
        opening_radius: mm(0.0),
        bottom_radius: mm(0.0),
        bottom_width: mm(6.76),
        top_width: mm(1.5),
        bottom_side_radius: mm(0.0),
        top_side_radius: mm(0.0),
        top_side_width: mm(8.0),
        bottom_side_width: mm(6.76),
        bottom_height: mm(0.0),
        side_height: mm(5.54),
        top_height: mm(0.5),
    }
    .try_into()
    .expect("valid rotor slot")
}
// ANCHOR_END: rotor_slot

// ANCHOR: rotor_flux_barrier
pub fn rotor_flux_barrier(ferrite: Arc<Material>) -> V1rFluxBarrier {
    let mm = Length::new::<millimeter>;
    V1rFluxBarrier {
        yoke_distance: mm(4.5),
        relief_path_air_gap_width: mm(3.5),
        relief_path_length: mm(1.33),
        relief_path_width: mm(4.0),
        opening_angle: FRAC_PI_2,
        magnet_space_width: mm(10.0),
        magnet_space_height: mm(20.0),
        glue_gap: mm(0.2),
        leakage_path_width: mm(1.0),
        magnet_material: Some(ferrite), // Note 1
        cache: None,                    // Note 2
    }
}
// ANCHOR_END: rotor_flux_barrier

// ANCHOR: stator_core
pub fn stator_core(steel: Arc<Material>) -> RotCore {
    let mm = Length::new::<millimeter>;
    RotCore::new(RotCoreBuilder {
        air_gap_radius: mm(55.0),
        yoke_radius: mm(85.0),
        axial_length: mm(165.0),
        axial_coil_overhang: mm(0.0),
        skew_angle: 0.0,
        iron_fill_factor: IRON_FILL_FACTOR,
        material: steel,
        pole_pairs: POLE_PAIRS,
        air_gap: Box::new(SlottedAirGap::new(
            STATOR_SLOTS,
            false, // starts_in_slot_middle
            CarterFactorModel::Bin12,
            Arc::new(stator_slot()),
        )),
        flux_barrier: None,
    })
    .expect("valid stator core")
}
// ANCHOR_END: stator_core

// ANCHOR: rotor_core
pub fn rotor_core(steel: Arc<Material>, ferrite: Arc<Material>, slot: Arc<dyn Slot>) -> RotCore {
    let mm = Length::new::<millimeter>;
    RotCore::new(RotCoreBuilder {
        air_gap_radius: mm(54.4),
        yoke_radius: mm(19.0),
        axial_length: mm(165.0),
        axial_coil_overhang: mm(0.0),
        skew_angle: 0.0,
        iron_fill_factor: IRON_FILL_FACTOR,
        material: steel,
        pole_pairs: POLE_PAIRS,
        air_gap: Box::new(SlottedAirGap::new(
            ROTOR_SLOTS,
            false,
            CarterFactorModel::Bin12,
            slot,
        )),
        flux_barrier: Some(Box::new(rotor_flux_barrier(ferrite))),
    })
    .expect("valid rotor core")
}
// ANCHOR_END: rotor_core

// ANCHOR: stator_wire
pub fn stator_wire(copper: Arc<Material>) -> StrandedWire {
    let mm = Length::new::<millimeter>;
    let group = |diameter, insulation, count: usize| {
        // RoundWire also supports hollow conductors. Our strands are solid.
        let inner_diameter = mm(0.0);
        let wire = RoundWire::new(
            Arc::clone(&copper),
            mm(diameter),
            inner_diameter,
            mm(insulation),
        )
        .expect("valid round wire");
        let count = NonZeroUsize::new(count).expect("nonzero strand count");
        WireGroup::new(wire, count)
    };
    let groups = vec![group(0.67, 0.05025, 2), group(0.71, 0.05325, 3)];
    StrandedWire::new(groups).expect("valid stranded wire")
}
// ANCHOR_END: stator_wire

// ANCHOR: stator_wire_sff
pub fn stator_wire_sff(copper: Arc<Material>) -> SffWire {
    let conductor = 0.43413038;
    let overall = 0.57413742;
    SffWire::new(copper, conductor, overall).expect("valid fill factors")
}
// ANCHOR_END: stator_wire_sff

// ANCHOR: rotor_bar
pub fn rotor_bar(copper: Arc<Material>) -> RectangularWire {
    let mm = Length::new::<millimeter>;
    RectangularWire::new(copper, mm(5.5), mm(6.7), mm(0.0)).expect("valid rotor bar")
}
// ANCHOR_END: rotor_bar

// ANCHOR: stator_layout
pub fn stator_layout(slots: u16) -> DistributedWinding {
    DistributedWinding::new(DistributedMinimalBuilder {
        slots: NonZeroU16::new(slots).expect("not zero"),
        pole_pairs: POLE_PAIRS,
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(1).expect("not zero"),
        winding_table_constructor: WindingTableConstructor::Tingley,
        coil_throw_reduction: 0,
        zone_shift: 0,
    })
    .expect("valid distributed winding")
}
// ANCHOR_END: stator_layout

// ANCHOR: stator_winding
pub fn stator_winding(copper: Arc<Material>) -> DistributedWinding {
    DistributedWinding::new(DistributedBuilder {
        slots: STATOR_SLOTS,
        pole_pairs: POLE_PAIRS,
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(1).expect("not zero"), // Single-layer winding
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: NonZeroUsize::new(30).expect("not zero"),
        parallel_paths: NonZeroU16::new(1).expect("not zero"),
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

// ANCHOR: stator
pub fn stator(
    steel: Arc<Material>,
    copper: Arc<Material>,
) -> Result<RotAssembly, stem_machine::error::Error> {
    RotAssembly::new(
        stator_core(steel),
        Some(Arc::new(stator_winding(copper))),
        None, // No surface magnets
        None, // No sleeve
    )
}
// ANCHOR_END: stator

// ANCHOR: rotor
pub fn rotor(
    steel: Arc<Material>,
    copper: Arc<Material>,
    ferrite: Arc<Material>,
) -> Result<RotAssembly, stem_machine::error::Error> {
    let mut rotor = RotAssembly::new(
        rotor_core(steel, ferrite, Arc::new(rotor_slot())),
        Some(Arc::new(rotor_winding(copper))),
        None, // The interior magnets are part of the rotor core
        None,
    )?;
    rotor.set_is_stator(false);
    Ok(rotor)
}
// ANCHOR_END: rotor

// ANCHOR: machine
pub fn build() -> Result<RotMachine, stem_machine::error::Error> {
    let steel: Arc<Material> = m270_50a();
    let copper: Arc<Material> = copper();
    let stator = stator(steel.clone(), copper.clone())?;
    let rotor = rotor(steel, copper, nmf_12j())?;
    RotMachine::new("FLS-364 V1".into(), stator, rotor)
}
// ANCHOR_END: machine
