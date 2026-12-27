//! HEFIE2 112L-4, adapted from the `stem_machine` 0.2.0 test database.

use std::sync::Arc;

use serde_mosaic::DatabaseManager;
use stem_machine::prelude::*;

fn stator_winding(copper: Arc<Material>) -> Result<DistributedWinding, Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let strand = RoundWire::new(copper, mm(0.63), mm(0.0), mm(0.04725))?;
    let wire = StrandedWire::new(vec![WireGroup::new(strand, 3.try_into()?)])?;
    Ok(DistributedWinding::new(DistributedBuilder {
        slots: 36.try_into()?,
        pole_pairs: 2.try_into()?,
        phases: 3.try_into()?,
        layers: 1.try_into()?,
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: 42.try_into()?,
        parallel_paths: 1.try_into()?,
        connection: Connection::Delta,
        end_winding_leakage_coefficient: 0.25,
        wire: Arc::new(wire),
        end_winding_half_turn_length_override: None,
        coil_throw_reduction: 0,
        zone_shift: 0,
        concentric_coils: false,
    })?)
}

fn stator_slot() -> Result<SemiTrapezoidSlot, stem_machine::stem_slot::error::Error> {
    let mm = Length::new::<millimeter>;
    SemiTrapezoidWithoutSlopesBuilder {
        bottom_width: mm(6.91),
        opening_width: mm(2.5),
        height: mm(17.3),
        opening_height: mm(0.62),
        slot_angle: 10.0_f64.to_radians(),
        bottom_radius: mm(1.2),
        top_radius: mm(1.0),
        opening_radius: mm(0.0),
        consider_tooth_tip_leakage: true,
    }
    .try_into()
}

// ANCHOR: hefie2_rotor_slot
fn rotor_slot() -> Result<SemiTrapezoidSlot, stem_machine::stem_slot::error::Error> {
    let mm = Length::new::<millimeter>;
    let bottom_radius = mm(0.486_391_786_723_084_3);
    SemiTrapezoidWithoutSlopesBuilder {
        bottom_width: 2.0 * bottom_radius,
        opening_width: mm(1.1),
        height: mm(17.93),
        opening_height: mm(0.68),
        slot_angle: -std::f64::consts::TAU / 28.0,
        bottom_radius,
        top_radius: mm(1.88),
        opening_radius: mm(0.0),
        consider_tooth_tip_leakage: true,
    }
    .try_into()
}
// ANCHOR_END: hefie2_rotor_slot

pub fn build(database: &mut DatabaseManager) -> Result<RotMachine, Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let winding = stator_winding(Arc::new(database.read("Copper")?))?;
    let mut core = RotCoreBuilder {
        air_gap_radius: mm(51.5),
        yoke_radius: mm(85.0),
        axial_length: mm(165.0),
        axial_coil_overhang: mm(6.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: Arc::new(database.read("M800-50A")?),
        pole_pairs: winding.pole_pairs(),
        air_gap: Box::new(SlottedAirGap::new(
            winding.slots(),
            false,
            CarterFactorModel::Bin12,
            Arc::new(stator_slot()?),
        )),
        flux_barrier: None,
    };
    let stator = RotAssembly::new(
        RotCore::new(core.clone())?,
        Some(Arc::new(winding)),
        None,
        None,
    )?;

    // ANCHOR: hefie2_rotor
    let aluminium = Arc::new(database.read("Die-cast aluminium")?);
    let cage = SquirrelCageWinding::new(SquirrelCageBuilder {
        slots: 28.try_into()?,
        pole_pairs: core.pole_pairs,
        end_winding_leakage_coefficient: 0.35,
        wire: Arc::new(CastWire::new(aluminium)),
        end_ring_width: mm(11.0),
        end_ring_height: mm(22.0),
        consider_current_displacement: true,
    })?;

    core.air_gap_radius = mm(51.25);
    core.yoke_radius = mm(19.0);
    core.axial_coil_overhang = mm(0.0);
    core.air_gap = Box::new(SlottedAirGap::new(
        cage.slots(),
        false,
        CarterFactorModel::Bin12,
        Arc::new(rotor_slot()?),
    ));
    let rotor = RotAssembly::new(RotCore::new(core)?, Some(Arc::new(cage)), None, None)?;
    let motor = RotMachine::new("HEFIE2 112L-4".into(), stator, rotor)?;
    // ANCHOR_END: hefie2_rotor
    Ok(motor)
}
