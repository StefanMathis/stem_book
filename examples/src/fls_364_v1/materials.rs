use std::sync::Arc;

use stem_machine::prelude::*;

// ANCHOR: steel
pub fn electrical_steel() -> Arc<Material> {
    let mut steel = Material::default();
    steel.set_name("M270-50A".into());
    steel.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(7650.0).into());
    Arc::new(steel)
}
// ANCHOR_END: steel

// ANCHOR: constant_copper
pub fn copper_at_20_c() -> Material {
    let mut copper = Material::default();
    copper.set_name("Copper".into());
    copper.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(8920.0).into());
    let resistivity = ElectricalResistivity::new::<ohm_meter>(1e-6 / 56.0);
    copper.set_electrical_resistivity(resistivity.into());
    copper
}
// ANCHOR_END: constant_copper

// ANCHOR: variable_copper
pub fn copper() -> Arc<Material> {
    let mut copper = copper_at_20_c();
    let reference = copper.electrical_resistivity().eval(&[]);
    let reference_temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
    let temperature_interval = DynQuantity::new(1.0, PredefUnit::Temperature);
    let coefficient = DynQuantity::new(0.00393, PredefUnit::None) / temperature_interval;
    let resistivity =
        unary::FirstOrderTaylor::new(reference.into(), coefficient, reference_temperature.into())
            .expect("valid resistivity law");
    copper.set_electrical_resistivity(VarQuantity::new(resistivity).expect("resistivity units"));
    Arc::new(copper)
}
// ANCHOR_END: variable_copper

// ANCHOR: ferrite
pub fn ferrite() -> Arc<Material> {
    let mut ferrite = Material::default();
    ferrite.set_name("NMF-12J 430mT".into());
    ferrite.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(4950.0).into());
    let reference = MagneticFluxDensity::new::<tesla>(0.43);
    let reference_temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
    let temperature_interval = DynQuantity::new(1.0, PredefUnit::Temperature);
    let coefficient = DynQuantity::new(-0.001733, PredefUnit::None) / temperature_interval;
    let remanence =
        unary::FirstOrderTaylor::new(reference.into(), coefficient, reference_temperature.into())
            .expect("valid remanence law");
    ferrite.set_remanence(VarQuantity::new(remanence).expect("flux density units"));
    Arc::new(ferrite)
}
// ANCHOR_END: ferrite
