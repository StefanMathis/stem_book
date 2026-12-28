use approxim::assert_abs_diff_eq;
use my_machines::{machines::linear_spm, persistence};
use stem_machine::prelude::*;

#[test]
fn compare_linear_spm_descriptions() -> Result<(), Box<dyn std::error::Error>> {
    let mut database = persistence::database()?;
    let built = linear_spm::build()?;
    let loaded: LinMachine = database.read("Linear SPM")?;

    for motor in [&built, &loaded] {
        assert_eq!(motor.stator().core().material().name(), "M270-50A");
        assert_eq!(motor.rotor().core().material().name(), "M270-50A");
        assert_eq!(motor.stator().slots(), 12);
        assert_eq!(motor.stator().winding_zones().count(), 24);
        assert_eq!(motor.rotor().num_surface_magnets(), 20);
        assert!(motor.rotor().winding().is_none());
        // Between the cores: a 5 mm air-gap winding, two 2 mm sleeves,
        // the 2 mm geometric air gap and a 5 mm magnet layer.
        let geometric_air_gap = motor.geometric_air_gap().get::<millimeter>();
        let core_air_gap = motor.core_air_gap().get::<millimeter>();
        assert_abs_diff_eq!(geometric_air_gap, 2.0, epsilon = 1e-12);
        assert_abs_diff_eq!(core_air_gap, 16.0, epsilon = 1e-12);
        // Neither smooth core needs a slotting correction.
        assert_eq!(motor.effective_air_gap(), motor.core_air_gap());
        // Twenty 20 × 8 × 5 mm³ blocks of NMF-12J ferrite at 4950 kg/m³.
        let mass = motor.rotor().surface_magnets_mass().eval(&[]);
        assert_abs_diff_eq!(mass.get::<kilogram>(), 0.0792, epsilon = 1e-12);
    }
    assert_eq!(built.mass().eval(&[]), loaded.mass().eval(&[]));
    let phase = std::num::NonZeroU16::MIN;
    let inputs = [ThermodynamicTemperature::new::<degree_celsius>(20.0).into()];
    assert_eq!(
        built.stator().resistance(phase).eval(&inputs),
        loaded.stator().resistance(phase).eval(&inputs)
    );
    Ok(())
}
