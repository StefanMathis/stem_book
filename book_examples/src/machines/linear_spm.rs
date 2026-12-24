//! Illustrative linear motor adapted from the `stem_machine` example.

// ANCHOR: linear_spm
use std::sync::Arc;

use serde_mosaic::DatabaseManager;
use stem_machine::prelude::*;

pub fn build(database: &mut DatabaseManager) -> Result<LinMachine, Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let axial_length = mm(20.0);
    let sleeve = SleeveParams::new(Arc::new(database.read("GFRP")?), mm(2.0))?;

    // Stator: a double-layer tooth-coil winding in twelve air-gap zones.
    let wire = SffWire::new(Arc::new(database.read("Copper")?), 0.375, 0.4)?;
    let winding = ToothCoilWinding::new(ToothCoilBuilder {
        slots: 12.try_into()?,
        pole_pairs: 5.try_into()?,
        phases: 3.try_into()?,
        layers: 2.try_into()?,
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: 50.try_into()?,
        parallel_paths: 1.try_into()?,
        connection: Connection::Star,
        wire: Arc::new(wire),
        end_winding_leakage_coefficient: 0.25,
        end_winding_half_turn_length_override: None,
    })?;
    // A smooth core without slots: 11 mm high zones covering 60 % of each
    // 200 mm / 12 slot pitch, so each zone is 10 mm wide.
    let mut core = LinCoreBuilder {
        width: mm(200.0),
        height: mm(20.0),
        axial_length,
        axial_coil_overhang: mm(6.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: Arc::new(database.read("M330-35A")?),
        pole_pairs: winding.pole_pairs(),
        air_gap: Box::new(PlainAirGap {
            air_gap_winding_height: mm(11.0),
            winding_coverage: 0.6,
            num_segments: 0,
            starts_in_slot_middle: true,
            slots: 12,
        }),
        flux_barrier: None,
    };
    let stator = LinAssembly::new(
        LinCore::new(core.clone())?,
        Some(Arc::new(winding)),
        None,
        Some(sleeve.clone()),
    )?;

    // Rotor: two block magnets side by side on each pole of a smooth core.
    core.height = mm(10.0);
    core.axial_coil_overhang = mm(0.0);
    core.air_gap = Box::new(PlainAirGap::default());
    let smco = Arc::new(database.read("SmCo MEAS-Servo")?);
    let magnet = BlockMagnet::new(axial_length, mm(8.0), mm(5.0), mm(0.0), smco)?;
    let magnets = MagnetAssembly::new(magnet, 1.try_into()?, 2.try_into()?);
    let rotor = LinAssembly::new(LinCore::new(core)?, None, Some(magnets), Some(sleeve))?;

    // Specify the clearance between the two sleeves.
    let motor = LinMachine::new("Linear SPM".into(), stator, rotor, mm(2.0))?;
    Ok(motor)
}
// ANCHOR_END: linear_spm
