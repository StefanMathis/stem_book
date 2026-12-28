use std::{num::NonZeroU16, sync::Arc};

use approxim::{assert_abs_diff_eq, assert_relative_eq};
use my_machines::machines::fls_364_v1::{self, custom_slot::CustomRotorSlot};
use my_machines::{materials, persistence};
use stem_machine::prelude::*;

#[test]
fn round_trip_the_rust_description() {
    let motor = fls_364_v1::build().expect("valid machine");
    let (yaml, restored) = persistence::yaml_round_trip(&motor).expect("machine round trip");
    assert_eq!(motor.name(), restored.name());
    assert_eq!(motor.geometric_air_gap(), restored.geometric_air_gap());
    assert_eq!(motor.effective_air_gap(), restored.effective_air_gap());
    assert_eq!(motor.mass().eval(&[]), restored.mass().eval(&[]));

    // ANCHOR: check_resistance
    let phase = NonZeroU16::new(1).unwrap();
    let hot = ThermodynamicTemperature::new::<degree_celsius>(120.0);
    let expected = motor.stator().resistance(phase).eval(&[hot.into()]);
    let actual = restored.stator().resistance(phase).eval(&[hot.into()]);
    assert_abs_diff_eq!(actual.get::<ohm>(), expected.get::<ohm>(), epsilon = 1e-12);
    // ANCHOR_END: check_resistance

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fls_364_v1.yaml");
    let mut edited: serde_yaml::Value = serde_yaml::from_str(&yaml).unwrap();
    edited["stator"]["core"]["air_gap_radius"] = "55 mm".into();
    serde_yaml::to_writer(std::fs::File::create(&path).unwrap(), &edited).unwrap();
    let loaded = persistence::load_yaml(&path).unwrap();
    assert_eq!(loaded.geometric_air_gap(), restored.geometric_air_gap());

    let bare_yaml = serde_yaml::to_string(&motor).unwrap();
    let bare: RotMachine = serde_yaml::from_str(&bare_yaml).unwrap();
    assert_eq!(bare.geometric_air_gap(), restored.geometric_air_gap());

    // ANCHOR: wrong_dimensions
    let mut invalid: serde_yaml::Value = serde_yaml::from_str(&yaml).unwrap();
    assert!(invalid["stator"]["core"]["air_gap_radius"].is_string());
    invalid["stator"]["core"]["air_gap_radius"] = "55 kg".into();
    assert!(serde_yaml::from_value::<RotMachine>(invalid).is_err());
    // ANCHOR_END: wrong_dimensions

    let mut closed_gap: serde_yaml::Value = serde_yaml::from_str(&yaml).unwrap();
    closed_gap["rotor"]["core"]["air_gap_radius"] = "55 mm".into();
    assert!(serde_yaml::from_value::<RotMachine>(closed_gap).is_err());
}

#[test]
fn restore_a_rotor_core_with_a_custom_slot() {
    let core = fls_364_v1::rotor_core(
        materials::m270_50a(),
        materials::nmf_12j(),
        Arc::new(CustomRotorSlot),
    );
    let yaml = serde_yaml::to_string(&core).unwrap();
    let restored: RotCore = serde_yaml::from_str(&yaml).unwrap();
    let slot = restored.slot().expect("slotted rotor");
    assert_eq!(slot.type_id(), std::any::TypeId::of::<CustomRotorSlot>());
    assert_eq!(slot.outline(), CustomRotorSlot.outline());
}

#[test]
fn compare_additional_materials_with_database() -> Result<(), Box<dyn std::error::Error>> {
    let mut database = persistence::database()?;
    for material in [
        materials::die_cast_aluminium(),
        materials::m800_50a(),
        materials::gfrp(),
        materials::smco(),
        materials::m330_35a(),
    ] {
        let reference: Material = database.read(material.name())?;
        assert_eq!(
            material.relative_permeability(),
            reference.relative_permeability()
        );
        assert_eq!(material.iron_losses(), reference.iron_losses());
        assert_eq!(material.mass_density(), reference.mass_density());
        assert_eq!(material.heat_capacity(), reference.heat_capacity());
        assert_eq!(
            material.thermal_conductivity(),
            reference.thermal_conductivity()
        );
        for temp in [20.0, 120.0] {
            let inputs = [ThermodynamicTemperature::new::<degree_celsius>(temp).into()];
            // The YAML unit parser and the Rust constructors can round differently.
            for (actual, expected) in [
                (
                    material.remanence().eval(&inputs).value,
                    reference.remanence().eval(&inputs).value,
                ),
                (
                    material.intrinsic_coercivity().eval(&inputs).value,
                    reference.intrinsic_coercivity().eval(&inputs).value,
                ),
                (
                    material.electrical_resistivity().eval(&inputs).value,
                    reference.electrical_resistivity().eval(&inputs).value,
                ),
            ] {
                assert_relative_eq!(actual, expected, max_relative = 8.0 * f64::EPSILON);
            }
        }
    }
    Ok(())
}

#[test]
fn read_full_materials_from_database() {
    let mut database = persistence::database().unwrap();
    let motor: RotMachine = database.read("FLS-364 V1").expect("valid database entry");
    assert_eq!(motor.name(), "FLS-364 V1");
    let ferrite = materials::nmf_12j();
    let database_ferrite: Material = database.read(ferrite.name()).unwrap();
    assert_eq!(
        database_ferrite.relative_permeability(),
        ferrite.relative_permeability()
    );
    for temp in [20.0, 120.0, 650.0] {
        let inputs = [ThermodynamicTemperature::new::<degree_celsius>(temp).into()];
        assert_abs_diff_eq!(
            database_ferrite.remanence().eval(&inputs).get::<tesla>(),
            ferrite.remanence().eval(&inputs).get::<tesla>(),
            epsilon = 1e-12
        );
    }
    let database_steel = motor.stator().core().material();
    let steel = materials::m270_50a();
    assert_eq!(database_steel.iron_losses(), steel.iron_losses());
    assert_eq!(
        database_steel.relative_permeability(),
        steel.relative_permeability()
    );
    assert_abs_diff_eq!(
        motor.geometric_air_gap().get::<millimeter>(),
        0.6,
        epsilon = 1e-12
    );
    let temperature = ThermodynamicTemperature::new::<degree_celsius>(120.0);
    let phase = NonZeroU16::new(1).unwrap();
    assert_abs_diff_eq!(
        motor
            .stator()
            .resistance(phase)
            .eval(&[temperature.into()])
            .get::<ohm>(),
        1.4148,
        epsilon = 1e-4
    );
}
