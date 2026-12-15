use std::{num::NonZeroU16, sync::Arc};

use approxim::assert_abs_diff_eq;
use stem_book_examples::fls_364_v1::{self, cores, materials, windings};
use stem_machine::prelude::*;

#[test]
fn evaluate_materials() {
    let steel = materials::electrical_steel();
    assert_eq!(
        steel
            .mass_density()
            .eval(&[])
            .get::<kilogram_per_cubic_meter>(),
        7650.0
    );

    let reference_temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
    let hot_temperature = ThermodynamicTemperature::new::<degree_celsius>(120.0);
    let constant = materials::copper_at_20_c();
    let copper = materials::copper();
    assert_eq!(
        constant.electrical_resistivity().eval(&[]),
        copper
            .electrical_resistivity()
            .eval(&[reference_temperature.into()])
    );
    let ferrite = materials::ferrite();
    assert_abs_diff_eq!(
        ferrite
            .remanence()
            .eval(&[hot_temperature.into()])
            .get::<tesla>(),
        0.43 * (1.0 - 0.001733 * 100.0),
        epsilon = 1e-12
    );
}

#[test]
fn rejects_a_winding_with_the_wrong_slot_count() {
    // ANCHOR: wrong_slot_count
    let core = cores::stator_core(materials::electrical_steel()); // 36 slots
    let cage = windings::rotor_winding(materials::copper()); // 28 slots
    let result = RotAssembly::new(core, Some(Arc::new(cage)), None, None);
    assert!(result.is_err());
    // ANCHOR_END: wrong_slot_count
}

#[test]
fn evaluate_the_finished_machine() {
    let motor = fls_364_v1::build().expect("valid machine");

    // ANCHOR: check_geometry
    assert_eq!(motor.stator().slots(), 36);
    assert_eq!(motor.rotor().slots(), 28);
    assert_eq!(motor.stator().pole_pairs().get(), 2);
    assert_eq!(motor.rotor().pole_pairs().get(), 2);
    let gap = motor.geometric_air_gap();
    assert_abs_diff_eq!(gap.get::<millimeter>(), 55.0 - 54.4, epsilon = 1e-12);
    assert_eq!(motor.core_air_gap(), gap);
    assert!(motor.effective_air_gap() > gap);
    // ANCHOR_END: check_geometry

    // ANCHOR: stator_fill_factors
    let stator = motor.stator();
    assert_abs_diff_eq!(
        stator.slot_fill_factor_conductor_at(0),
        0.434,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(stator.slot_fill_factor_overall_at(0), 0.574, epsilon = 1e-3);
    // ANCHOR_END: stator_fill_factors

    let phase = NonZeroU16::new(1).unwrap();
    let resistance = stator.resistance(phase);
    let cold = ThermodynamicTemperature::new::<degree_celsius>(20.0);
    let hot = ThermodynamicTemperature::new::<degree_celsius>(120.0);
    let r_cold = resistance.eval(&[cold.into()]).get::<ohm>();
    let r_hot = resistance.eval(&[hot.into()]).get::<ohm>();
    assert_abs_diff_eq!(r_cold, 1.0157, epsilon = 1e-4);
    assert_abs_diff_eq!(r_hot / r_cold, 1.0 + 0.00393 * 100.0, epsilon = 1e-12);
    assert_abs_diff_eq!(
        stator
            .leakage_inductance(phase)
            .eval(&[])
            .get::<millihenry>(),
        7.555,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.mass().eval(&[]).get::<kilogram>(),
        25.599,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.inertia().eval(&[]).get::<kilogram_square_meter>(),
        0.017106,
        epsilon = 1e-6
    );
    assert_abs_diff_eq!(
        motor
            .rotor()
            .interior_magnets_mass()
            .eval(&[])
            .get::<kilogram>(),
        1.3068,
        epsilon = 1e-12
    );
}

#[test]
fn inspect_a_machine_whose_type_is_known_at_runtime() {
    let motor = fls_364_v1::build().expect("valid machine");
    // ANCHOR: machine_enum
    let machine: Machine = motor.into();
    let stator: AssemblyRef<'_> = machine.stator();
    assert_eq!(stator.slots(), 36);
    // ANCHOR_END: machine_enum
}

#[cfg(feature = "plot")]
#[test]
fn draw_the_book_figures() {
    let dir = tempfile::tempdir().unwrap();
    let motor = fls_364_v1::build().expect("valid machine");
    stem_book_examples::visualization::plot_book_figures(&motor, dir.path()).unwrap();

    for name in [
        "fls_364_v1",
        "stator_slot",
        "rotor_slot",
        "stator_core",
        "rotor_core",
        "stator_assembly",
        "rotor_assembly",
    ] {
        let svg = std::fs::read_to_string(dir.path().join(format!("{name}.svg"))).unwrap();
        assert!(svg.contains("<svg") && svg.contains("<path"), "{name}");
    }
}
