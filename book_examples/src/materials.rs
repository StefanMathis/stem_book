// ANCHOR: imports
use std::sync::Arc;
use stem_machine::prelude::*;
// ANCHOR_END: imports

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

pub fn nmf_12j() -> Arc<Material> {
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
pub fn m270_50a() -> Arc<Material> {
    let mut steel = Material::default();
    steel.set_name("M270-50A".into());
    steel.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(7650.0).into());
    steel.set_relative_permeability(VarQuantity::new(steel_permeability()).expect("dimensionless"));
    steel.set_iron_losses(VarQuantity::new(steel_losses()).expect("specific power"));
    Arc::new(steel)
}
// ANCHOR_END: steel

// ANCHOR: hefie2_materials
// Material data adapted from stem_test_database (MIT).
pub fn die_cast_aluminium() -> Arc<Material> {
    let mut aluminium = Material::default();
    aluminium.set_name("Die-cast aluminium".into());
    aluminium.set_relative_permeability(1.000022.into());
    aluminium.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(2700.0).into());
    let rho = unary::FirstOrderTaylor::new(
        ElectricalResistivity::new::<ohm_meter>(1e-6 / 37.0).into(),
        DynQuantity::new(0.004, PredefUnit::None) / DynQuantity::new(1.0, PredefUnit::Temperature),
        ThermodynamicTemperature::new::<degree_celsius>(20.0).into(),
    )
    .expect("slope in inverse kelvin");
    aluminium.set_electrical_resistivity(VarQuantity::new(rho).expect("resistivity"));
    aluminium
        .set_heat_capacity(SpecificHeatCapacity::new::<joule_per_kilogram_kelvin>(897.0).into());
    aluminium
        .set_thermal_conductivity(ThermalConductivity::new::<watt_per_meter_kelvin>(237.0).into());
    Arc::new(aluminium)
}

pub fn m800_50a() -> Arc<Material> {
    let h = [
        0.0, 130.0, 141.0, 153.0, 166.0, 181.0, 198.0, 221.0, 252.0, 304.0, 409.0, 680.0, 1540.0,
        3789.0, 7752.0, 13730.0,
    ];
    let j = [
        0.0, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.9,
    ];
    let curve = PolarizationCurve::new(
        h.map(MagneticFieldStrength::new::<ampere_per_meter>).into(),
        j.map(MagneticFluxDensity::new::<tesla>).into(),
        0.95,
    )
    .expect("valid polarisation curve");
    let mu = FerromagneticPermeability::from_polarization(curve).expect("valid permeability");

    // Specific losses in W/kg at peak flux densities of 0.5 T, 0.6 T, ...
    let peaks = [
        0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.9,
    ]
    .map(MagneticFluxDensity::new::<tesla>);
    let losses = IronLossData(vec![
        IronLossCharacteristic::from_vecs(
            Frequency::new::<hertz>(50.0),
            &peaks,
            &[
                0.86, 1.16, 1.47, 1.82, 2.2, 2.6, 3.06, 3.57, 4.14, 4.79, 5.52, 6.37, 7.08, 7.65,
                8.12,
            ]
            .map(SpecificPower::new::<watt_per_kilogram>),
        ),
        IronLossCharacteristic::from_vecs(
            Frequency::new::<hertz>(100.0),
            &peaks[..11],
            &[
                1.93, 2.62, 3.38, 4.22, 5.15, 6.19, 7.34, 8.65, 10.11, 11.74, 13.56,
            ]
            .map(SpecificPower::new::<watt_per_kilogram>),
        ),
        IronLossCharacteristic::from_vecs(
            Frequency::new::<hertz>(200.0),
            &peaks[..11],
            &[
                4.63, 6.37, 8.35, 10.59, 13.2, 16.15, 19.31, 23.08, 27.24, 32.42, 37.56,
            ]
            .map(SpecificPower::new::<watt_per_kilogram>),
        ),
    ]);
    let jordan = JordanModel::try_from(losses).expect("valid loss data");
    let mut steel = Material::default();
    steel.set_name("M800-50A".into());
    steel.set_relative_permeability(VarQuantity::new(mu).expect("dimensionless"));
    steel.set_iron_losses(VarQuantity::new(jordan).expect("specific power"));
    steel.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(7650.0).into());
    steel.set_intrinsic_coercivity(MagneticFieldStrength::new::<ampere_per_meter>(5.0).into());
    steel.set_electrical_resistivity(ElectricalResistivity::new::<ohm_meter>(0.48e-6).into());
    steel.set_heat_capacity(SpecificHeatCapacity::new::<joule_per_kilogram_kelvin>(435.0).into());
    steel.set_thermal_conductivity(ThermalConductivity::new::<watt_per_meter_kelvin>(30.0).into());
    Arc::new(steel)
}
// ANCHOR_END: hefie2_materials

// ANCHOR: linear_materials
// Illustrative sleeve properties.
pub fn gfrp() -> Arc<Material> {
    let mut sleeve = Material::default();
    sleeve.set_name("GFRP".into());
    sleeve.set_relative_permeability(1.0.into());
    sleeve.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(1900.0).into());
    Arc::new(sleeve)
}

// Material data adapted from stem_test_database (MIT).
pub fn smco() -> Arc<Material> {
    let mut magnet = Material::default();
    magnet.set_name("SmCo MEAS-Servo".into());
    magnet.set_relative_permeability(1.05.into());
    magnet.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(8300.0).into());
    let temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
    let interval = DynQuantity::new(1.0, PredefUnit::Temperature);
    let remanence = unary::FirstOrderTaylor::new(
        MagneticFluxDensity::new::<tesla>(1.04).into(),
        DynQuantity::new(-0.00035, PredefUnit::None) / interval,
        temperature.into(),
    )
    .expect("slope in inverse kelvin");
    magnet.set_remanence(VarQuantity::new(remanence).expect("flux density"));
    let rho = unary::FirstOrderTaylor::new(
        ElectricalResistivity::new::<ohm_meter>(0.8e-6).into(),
        DynQuantity::new(0.00375, PredefUnit::None) / interval,
        temperature.into(),
    )
    .expect("slope in inverse kelvin");
    magnet.set_electrical_resistivity(VarQuantity::new(rho).expect("resistivity"));
    let coercivity = unary::FirstOrderTaylor::new(
        MagneticFieldStrength::new::<ampere_per_meter>(2e6).into(),
        DynQuantity::new(-0.0011, PredefUnit::None) / interval,
        temperature.into(),
    )
    .expect("slope in inverse kelvin");
    magnet.set_intrinsic_coercivity(VarQuantity::new(coercivity).expect("field strength"));
    magnet.set_heat_capacity(SpecificHeatCapacity::new::<joule_per_kilogram_kelvin>(370.0).into());
    magnet.set_thermal_conductivity(ThermalConductivity::new::<watt_per_meter_kelvin>(10.0).into());
    Arc::new(magnet)
}

pub fn m330_35a() -> Arc<Material> {
    let h = [
        0.0, 12.0, 23.0, 33.0, 42.0, 57.0, 66.0, 78.0, 92.0, 111.0, 139.0, 185.0, 285.0, 601.0,
        1632.0, 3689.0, 6871.0, 11650.0, 19447.0, 30667.0, 47284.0, 71429.0, 105915.0, 154405.0,
        221611.0, 225228.0,
    ];
    let b = [
        0.0, 0.097, 0.194, 0.291, 0.388, 0.582, 0.679, 0.776, 0.873, 0.97, 1.067, 1.164, 1.261,
        1.359, 1.457, 1.557, 1.658, 1.761, 1.867, 1.967, 2.067, 2.167, 2.267, 2.367, 2.467, 2.472,
    ];
    let curve = MagnetizationCurve::new(
        h.map(MagneticFieldStrength::new::<ampere_per_meter>).into(),
        b.map(MagneticFluxDensity::new::<tesla>).into(),
        0.95,
    )
    .expect("valid magnetisation curve");
    let mu = FerromagneticPermeability::from_magnetization(curve).expect("valid permeability");
    let losses = JordanModel {
        hysteresis_coefficient: SpecificPower::new::<watt_per_kilogram>(2.7),
        eddy_current_coefficient: SpecificPower::new::<watt_per_kilogram>(0.675),
    };
    let mut steel = Material::default();
    steel.set_name("M330-35A".into());
    steel.set_relative_permeability(VarQuantity::new(mu).expect("dimensionless"));
    steel.set_iron_losses(VarQuantity::new(losses).expect("specific power"));
    steel.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(7650.0).into());
    steel.set_intrinsic_coercivity(MagneticFieldStrength::new::<ampere_per_meter>(5.0).into());
    steel.set_electrical_resistivity(ElectricalResistivity::new::<ohm_meter>(0.48e-6).into());
    steel.set_heat_capacity(SpecificHeatCapacity::new::<joule_per_kilogram_kelvin>(435.0).into());
    steel.set_thermal_conductivity(ThermalConductivity::new::<watt_per_meter_kelvin>(30.0).into());
    Arc::new(steel)
}
// ANCHOR_END: linear_materials
