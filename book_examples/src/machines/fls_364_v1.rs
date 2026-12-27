//! FLS-364 V1 geometry and winding data adapted from the `stem_machine` example.
//! See Stefan Mathis, *Permanentmagneterregte Line-Start-Antriebe in Ferrittechnik*,
//! 2019, <https://kluedo.ub.rptu.de/frontdoor/index/index/docId/8192>.

pub mod custom_slot;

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

// ANCHOR: constant_copper
pub fn copper_const() -> Arc<Material> {
    let mut copper = Material::default();
    copper.set_name("Copper".into());

    let mass_density: VarQuantity<MassDensity> =
        MassDensity::new::<kilogram_per_cubic_meter>(8920.0).into();
    copper.set_mass_density(mass_density);

    let resistivity: VarQuantity<ElectricalResistivity> =
        ElectricalResistivity::new::<ohm_meter>(1e-6 / 56.0).into();
    copper.set_electrical_resistivity(resistivity);

    Arc::new(copper)
}
// ANCHOR_END: constant_copper

// ANCHOR: variable_copper
pub fn copper() -> Arc<Material> {
    let mut copper = Material::default();
    copper.set_name("Copper".into());

    // Keep the mass density constant
    let mass_density: VarQuantity<MassDensity> =
        MassDensity::new::<kilogram_per_cubic_meter>(8920.0).into();
    copper.set_mass_density(mass_density);

    // Resistivity at the reference temperature of 20 °C.
    let rho_ref = ElectricalResistivity::new::<ohm_meter>(1e-6 / 56.0);
    // Relative temperature coefficient at 20 °C, in inverse kelvin.
    let alpha = DynQuantity::new(0.00393, PredefUnit::None)
        / DynQuantity::new(1.0, PredefUnit::Temperature);
    let t_ref = ThermodynamicTemperature::new::<degree_celsius>(20.0);

    // Note 1
    let first_order_taylor = var_quantity::unary::FirstOrderTaylor::new(
        DynQuantity::from(rho_ref),
        alpha,
        DynQuantity::from(t_ref),
    )
    .expect("alpha has units of inverse temperature");

    // Note 2
    copper.set_electrical_resistivity(
        VarQuantity::new(first_order_taylor)
            .expect("rho_ref has dimension of electrical resistivity"),
    );

    Arc::new(copper)
}
// ANCHOR_END: variable_copper

// ANCHOR: ferrite
pub fn ferrite_remanence() -> VarQuantity<MagneticFluxDensity> {
    let reference = MagneticFluxDensity::new::<tesla>(0.43);
    let reference_temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
    let temperature_interval = DynQuantity::new(1.0, PredefUnit::Temperature);
    let coefficient = DynQuantity::new(-0.001733, PredefUnit::None) / temperature_interval;
    let first_order_taylor =
        unary::FirstOrderTaylor::new(reference.into(), coefficient, reference_temperature.into())
            .expect("alpha has units of inverse temperature");
    VarQuantity::new(first_order_taylor).expect("reference has units of magnetic flux density")
}

pub fn ferrite() -> Arc<Material> {
    let mut ferrite = Material::default();
    ferrite.set_name("NMF-12J 430mT".into());
    ferrite.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(4950.0).into());
    ferrite.set_relative_permeability(1.05.into());

    // Bound the magnitude of the remanence from below.
    let remanence = ferrite_remanence().clamp(
        MagneticFluxDensity::new::<tesla>(0.0),
        MagneticFluxDensity::new::<tesla>(f64::INFINITY),
    );

    ferrite.set_remanence(remanence);
    Arc::new(ferrite)
}
// ANCHOR_END: ferrite

// ANCHOR: permeability
// Note 1
pub(crate) const IRON_FILL_FACTOR: f64 = 0.95;

pub const H_A_PER_M: [f64; 27] = [
    0.0, 11.57, 22.11, 31.71, 40.47, 48.50, 55.29, 64.02, 75.66, 89.24, 107.67, 134.83, 179.45,
    276.45, 582.98, 1583.11, 3578.65, 6665.91, 11303.32, 18871.00, 29765.16, 45905.16, 69372.42,
    102918.79, 150142.01, 215692.99, 219224.15,
];
pub const B_TESLA: [f64; 27] = [
    0.0, 0.0970, 0.1940, 0.2910, 0.3880, 0.4851, 0.5821, 0.6791, 0.7761, 0.8731, 0.9701, 1.0672,
    1.1642, 1.2614, 1.3588, 1.4571, 1.5566, 1.6576, 1.7606, 1.8674, 1.9674, 2.0674, 2.1674, 2.2674,
    2.3674, 2.4674, 2.4720,
];

pub fn steel_permeability() -> FerromagneticPermeability {
    // Note 2
    let curve = MagnetizationCurve::new(
        H_A_PER_M
            .map(MagneticFieldStrength::new::<ampere_per_meter>)
            .into(),
        B_TESLA.map(MagneticFluxDensity::new::<tesla>).into(),
        IRON_FILL_FACTOR,
    )
    .expect("valid magnetization curve");
    FerromagneticPermeability::from_magnetization(curve).expect("valid permeability splines")
}
// ANCHOR_END: permeability

// ANCHOR: losses
pub fn steel_losses() -> JordanModel {
    JordanModel {
        hysteresis_coefficient: SpecificPower::new::<watt_per_kilogram>(2.109),
        eddy_current_coefficient: SpecificPower::new::<watt_per_kilogram>(0.5977),
    }
}
// ANCHOR_END: losses

// ANCHOR: steel
pub fn electrical_steel() -> Arc<Material> {
    let mut steel = Material::default();
    steel.set_name("M270-50A".into());
    steel.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(7650.0).into());
    steel.set_relative_permeability(VarQuantity::new(steel_permeability()).expect("dimensionless"));
    steel.set_iron_losses(VarQuantity::new(steel_losses()).expect("specific power"));
    Arc::new(steel)
}
// ANCHOR_END: steel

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
        WireGroup::new(wire, count.try_into().expect("nonzero strand count"))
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
    let steel: Arc<Material> = electrical_steel();
    let copper: Arc<Material> = copper();
    let stator = stator(steel.clone(), copper.clone())?;
    let rotor = rotor(steel, copper, ferrite())?;
    RotMachine::new("FLS-364 V1".into(), stator, rotor)
}
// ANCHOR_END: machine
