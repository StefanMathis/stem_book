// ANCHOR: asm112_stator
//! ASM112 IE2 4 kW, a four-pole asynchronous motor with a cast aluminium cage.

use std::{
    num::{NonZeroU16, NonZeroUsize},
    sync::Arc,
};

use stem_machine::prelude::*;

use crate::materials::{copper, die_cast_aluminium, m800_50a};

const POLE_PAIRS: NonZeroU16 = NonZeroU16::new(2).expect("compile-time error if 0");

fn stator_winding(copper: Arc<Material>) -> Result<DistributedWinding, Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let strand = RoundWire::new(copper, mm(0.63), mm(0.0), mm(0.04725))?;
    let count = NonZeroUsize::new(3).expect("not zero");
    let wire = StrandedWire::new(vec![WireGroup::new(strand, count)])?;
    Ok(DistributedWinding::new(DistributedBuilder {
        slots: NonZeroU16::new(36).expect("not zero"),
        pole_pairs: POLE_PAIRS,
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(1).expect("not zero"),
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: NonZeroUsize::new(42).expect("not zero"),
        parallel_paths: NonZeroU16::new(1).expect("not zero"),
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

fn stator(steel: Arc<Material>) -> Result<RotAssembly, Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let winding = stator_winding(copper())?;
    let core = RotCore::new(RotCoreBuilder {
        air_gap_radius: mm(51.5),
        yoke_radius: mm(85.0),
        axial_length: mm(165.0),
        axial_coil_overhang: mm(6.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: steel,
        pole_pairs: winding.pole_pairs(),
        air_gap: Box::new(SlottedAirGap::new(
            winding.slots(),
            false,
            CarterFactorModel::Bin12,
            Arc::new(stator_slot()?),
        )),
        flux_barrier: None,
    })?;
    Ok(RotAssembly::new(core, Some(Arc::new(winding)), None, None)?)
}
// ANCHOR_END: asm112_stator

// ANCHOR: asm112_rotor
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

fn rotor(steel: Arc<Material>) -> Result<RotAssembly, Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let cage = SquirrelCageWinding::new(SquirrelCageBuilder {
        slots: NonZeroU16::new(28).expect("not zero"),
        pole_pairs: POLE_PAIRS,
        end_winding_leakage_coefficient: 0.35,
        wire: Arc::new(CastWire::new(die_cast_aluminium())),
        end_ring_width: mm(11.0),
        end_ring_height: mm(22.0),
        consider_current_displacement: true,
    })?;

    let core = RotCore::new(RotCoreBuilder {
        air_gap_radius: mm(51.25),
        yoke_radius: mm(19.0),
        axial_length: mm(165.0),
        axial_coil_overhang: mm(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: steel,
        pole_pairs: cage.pole_pairs(),
        air_gap: Box::new(SlottedAirGap::new(
            cage.slots(),
            false,
            CarterFactorModel::Bin12,
            Arc::new(rotor_slot()?),
        )),
        flux_barrier: None,
    })?;
    let mut rotor = RotAssembly::new(core, Some(Arc::new(cage)), None, None)?;
    rotor.set_is_stator(false);
    Ok(rotor)
}
// ANCHOR_END: asm112_rotor

// ANCHOR: asm112_build
pub fn build() -> Result<RotMachine, Box<dyn std::error::Error>> {
    let steel = m800_50a();
    let stator = stator(steel.clone())?;
    let rotor = rotor(steel)?;
    Ok(RotMachine::new("ASM112 IE2 4 kW".into(), stator, rotor)?)
}
// ANCHOR_END: asm112_build
