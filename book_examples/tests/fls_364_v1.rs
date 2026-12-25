use std::{num::NonZeroU16, sync::Arc};

use approxim::assert_abs_diff_eq;
use book_examples::machines::fls_364_v1::{
    self, copper, copper_const, custom_slot::CustomRotorSlot, electrical_steel, ferrite,
};
use stem_machine::prelude::*;

#[test]
fn evaluate_materials() {
    let steel = electrical_steel();
    assert_eq!(
        steel
            .mass_density()
            .eval(&[])
            .get::<kilogram_per_cubic_meter>(),
        7650.0
    );

    let reference_temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
    let hot_temperature = ThermodynamicTemperature::new::<degree_celsius>(120.0);
    let constant = copper_const();
    let copper = copper();
    assert_eq!(
        constant.electrical_resistivity().eval(&[]),
        copper
            .electrical_resistivity()
            .eval(&[reference_temperature.into()])
    );
    let ferrite = ferrite();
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
fn lamination_properties_match_the_sheet_data() {
    let steel = electrical_steel();
    // At a tabulated H above the permeability maximum, the stack averages
    // the flux densities in the steel and the nonmagnetic insulation.
    let h = MagneticFieldStrength::new::<ampere_per_meter>(582.98);
    let air = VACUUM_PERMEABILITY_UNITLESS * h.get::<ampere_per_meter>();
    let stack = 0.95 * 1.3588 + 0.05 * air;
    let b = MagneticFluxDensity::new::<tesla>(stack);
    for input in [h.into(), b.into()] {
        let mu = steel.relative_permeability().eval(&[input]);
        // The two splines use resampled data, so check the stack flux
        // density to the nearest millitesla as quoted in the book.
        assert_eq!((mu * air * 1000.0).round(), 1291.0);
    }

    for (hz, peak, expected) in [
        (50.0, 1.5, 2.7067),
        (100.0, 1.5, 6.6088),
        (50.0, 1.0, 2.7067 / 2.25),
        (50.0, 0.0, 0.0),
    ] {
        let frequency = Frequency::new::<hertz>(hz);
        let b = MagneticFluxDensity::new::<tesla>(peak);
        let loss = steel.iron_losses().eval(&[b.into(), frequency.into()]);
        assert_abs_diff_eq!(loss.get::<watt_per_kilogram>(), expected, epsilon = 1e-14);
    }
}

#[test]
fn custom_rotor_slot_matches_the_drawing_and_the_predefined_slot() {
    let predefined = fls_364_v1::rotor_slot();
    let custom = CustomRotorSlot;
    // Two trapezoids, excluding the rectangular opening.
    let area = (6.76 + 8.0) * 5.54 / 2.0 + (8.0 + 1.5) * 0.5 / 2.0;
    assert_abs_diff_eq!(
        custom.winding_area().get::<square_millimeter>(),
        area,
        epsilon = 1e-12
    );

    let layout = fls_364_v1::rotor_winding(copper()).coil_layout();
    assert_eq!(layout, CoilLayout::Single);
    let coefficient = custom.self_inductance_leakage_coefficient(0, &layout);
    // Integrating the two linear width profiles separately gives 0.330738696.
    // stem_slot uses one 16-point rule across the change of slope.
    assert_abs_diff_eq!(coefficient, 0.330738696, epsilon = 4e-4);
    assert_abs_diff_eq!(
        coefficient,
        predefined.self_inductance_leakage_coefficient(0, &layout),
        epsilon = 1e-12
    );

    let reference = fls_364_v1::rotor_core(electrical_steel(), ferrite(), Arc::new(predefined));
    let alternate = fls_364_v1::rotor_core(electrical_steel(), ferrite(), Arc::new(custom));
    assert_abs_diff_eq!(
        alternate.cross_section_area().get::<square_meter>(),
        reference.cross_section_area().get::<square_meter>(),
        epsilon = 1e-15
    );
    assert_abs_diff_eq!(
        alternate.mass().eval(&[]).get::<kilogram>(),
        reference.mass().eval(&[]).get::<kilogram>(),
        epsilon = 1e-12
    );
}

#[test]
fn rejects_a_winding_with_the_wrong_slot_count() {
    let core = fls_364_v1::stator_core(electrical_steel()); // 36 slots
    let cage = fls_364_v1::rotor_winding(copper()); // 28 slots
    let result = RotAssembly::new(core, Some(Arc::new(cage)), None, None);
    assert!(result.is_err());
}

#[test]
fn evaluate_the_finished_machine() {
    let motor = fls_364_v1::build().expect("valid machine");

    assert_eq!(motor.stator().slots(), 36);
    assert_eq!(motor.rotor().slots(), 28);
    assert_eq!(motor.stator().pole_pairs().get(), 2);
    assert_eq!(motor.rotor().pole_pairs().get(), 2);
    let gap = motor.geometric_air_gap();
    assert_abs_diff_eq!(gap.get::<millimeter>(), 55.0 - 54.4, epsilon = 1e-12);
    assert_eq!(motor.core_air_gap(), gap);
    assert!(motor.effective_air_gap() > gap);

    let stator = motor.stator();
    assert_abs_diff_eq!(
        stator.slot_fill_factor_conductor_at(0),
        0.434,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(stator.slot_fill_factor_overall_at(0), 0.574, epsilon = 1e-3);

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
    let machine: Machine = motor.into();
    let stator: AssemblyRef<'_> = machine.stator();
    assert_eq!(stator.slots(), 36);
}

#[cfg(feature = "plot")]
#[test]
fn draw_fls_364_v1_figures() {
    let dir = tempfile::tempdir().unwrap();
    let motor = fls_364_v1::build().expect("valid machine");
    book_examples::visualization::plot_fls_364_v1(&motor, dir.path()).unwrap();

    for name in [
        "fls_364_v1",
        "stator_slot",
        "rotor_slot",
        "custom_slot",
        "slot_leakage",
        "rotor_flux_barrier",
        "steel_magnetization",
        "steel_permeability",
        "stator_core",
        "stator_single",
        "stator_double",
        "stator_wire",
        "stator_winding",
        "stator_winding_30",
        "stator_harmonics",
        "rotor_bar",
        "current_displacement",
        "rotor_resistance",
        "rotor_slot_leakage",
        "rotor_core",
        "rotor_pole",
        "stator_assembly",
        "rotor_assembly",
    ] {
        let svg = std::fs::read_to_string(dir.path().join(format!("{name}.svg"))).unwrap();
        assert!(svg.contains("<svg"), "{name}");
        // Plotters uses two-point polylines for axes and grid lines too.
        let has_curve = || {
            svg.split("points=\"").skip(1).any(|points| {
                points
                    .split_once('"')
                    .is_some_and(|(list, _)| list.split_whitespace().count() > 2)
            })
        };
        let has_data = match name {
            "steel_magnetization" | "steel_permeability" => has_curve() && svg.contains("<circle"),
            "rotor_resistance" | "rotor_slot_leakage" => {
                has_curve() && svg.lines().any(|s| s.trim() == "20 °C") && svg.contains("120 °C")
            }
            "stator_harmonics" => {
                svg.contains("36 slots")
                    && svg.contains("30 slots")
                    && svg.matches("<rect").count() > 1
            }
            _ => svg.contains("<path"),
        };
        assert!(has_data, "{name}");
    }
}
