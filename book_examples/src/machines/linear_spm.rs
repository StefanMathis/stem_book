// ANCHOR: linear_stator
//! Illustrative linear motor adapted from the `stem_machine` example.

use std::{
    num::{NonZeroU16, NonZeroUsize},
    sync::Arc,
};

use stem_machine::prelude::*;

use crate::materials::{IRON_FILL_FACTOR, copper, gfrp, m270_50a, nmf_12j};

const POLE_PAIRS: NonZeroU16 = NonZeroU16::new(5).expect("compile-time error if 0");

fn stator_winding() -> Result<ToothCoilWinding, Box<dyn std::error::Error>> {
    let wire = SffWire::new(copper(), 0.375, 0.4)?;
    Ok(ToothCoilWinding::new(ToothCoilBuilder {
        slots: NonZeroU16::new(12).expect("not zero"),
        pole_pairs: POLE_PAIRS,
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(2).expect("not zero"),
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: NonZeroUsize::new(50).expect("not zero"),
        parallel_paths: NonZeroU16::new(1).expect("not zero"),
        connection: Connection::Star,
        wire: Arc::new(wire),
        end_winding_leakage_coefficient: 0.25,
        end_winding_half_turn_length_override: None,
    })?)
}

fn stator(
    steel: Arc<Material>,
    sleeve: SleeveParams,
) -> Result<LinAssembly, Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let winding = stator_winding()?;

    let air_gap = PlainAirGap {
        air_gap_winding_height: mm(5.0),
        winding_coverage: 0.6, // 60 % of each slot pitch
        num_segments: 0,
        starts_in_slot_middle: true,
        slots: 12, // Twelve slot pitches, no slots in the steel
    };

    let core = LinCore::new(LinCoreBuilder {
        width: mm(200.0),
        height: mm(10.0),
        axial_length: mm(20.0),
        axial_coil_overhang: mm(6.0),
        skew_angle: 0.0,
        iron_fill_factor: IRON_FILL_FACTOR,
        material: steel,
        pole_pairs: winding.pole_pairs(),
        air_gap: Box::new(air_gap),
        flux_barrier: None,
    })?;
    Ok(LinAssembly::new(
        core,
        Some(Arc::new(winding)),
        None,
        Some(sleeve),
    )?)
}
// ANCHOR_END: linear_stator

// ANCHOR: linear_rotor
fn magnet_assembly(axial_length: Length) -> Result<MagnetAssembly, Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let num_axial = NonZeroUsize::new(1).expect("not zero");
    let num_tangential = NonZeroUsize::new(2).expect("not zero");
    let magnet_length = axial_length / num_axial.get() as f64;
    let magnet = BlockMagnet::new(magnet_length, mm(8.0), mm(5.0), mm(0.0), nmf_12j())?;
    Ok(MagnetAssembly::new(magnet, num_axial, num_tangential))
}

fn rotor(
    steel: Arc<Material>,
    sleeve: SleeveParams,
) -> Result<LinAssembly, Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let axial_length = mm(20.0);
    let core = LinCore::new(LinCoreBuilder {
        width: mm(200.0),
        height: mm(10.0),
        axial_length,
        axial_coil_overhang: mm(0.0),
        skew_angle: 0.0,
        iron_fill_factor: IRON_FILL_FACTOR,
        material: steel,
        pole_pairs: POLE_PAIRS,
        air_gap: Box::new(PlainAirGap::default()),
        flux_barrier: None,
    })?;

    let magnets = magnet_assembly(axial_length)?;
    let mut rotor = LinAssembly::new(core, None, Some(magnets), Some(sleeve))?;
    rotor.set_is_stator(false);
    Ok(rotor)
}
// ANCHOR_END: linear_rotor

// ANCHOR: linear_build
pub fn build() -> Result<LinMachine, Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let steel = m270_50a();
    let sleeve = SleeveParams::new(gfrp(), mm(2.0))?;
    let stator = stator(steel.clone(), sleeve.clone())?;
    let rotor = rotor(steel, sleeve)?;
    Ok(LinMachine::new(
        "Linear SPM".into(),
        stator,
        rotor,
        mm(2.0),
    )?)
}
// ANCHOR_END: linear_build
