use std::{fs::File, num::NonZeroU16};

use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected a JSON file")?;
    let motor: RotMachine = serde_json::from_reader(File::open(path)?)?;
    let rotor = motor.rotor();
    let cage = rotor.winding().ok_or("missing rotor winding")?;
    let bar = cage
        .wire_at(Zone { slot: 0, layer: 0 })
        .ok_or("missing bar")?;

    let temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
    let frequency = Frequency::new::<hertz>(50.0);
    let phase = NonZeroU16::new(1).expect("not zero");
    let resistance = rotor.resistance(phase);
    let r = |f: Frequency| {
        resistance
            .eval(&[temperature.into(), f.into()])
            .get::<microohm>()
    };
    let dc = r(Frequency::new::<hertz>(0.0));
    let ac = r(frequency);

    let material = bar.material();
    let conditions = [temperature.into()];
    let conductivity = 1.0 / material.electrical_resistivity().eval(&conditions);
    let mu_r = material.relative_permeability().eval(&conditions);
    let mut calculator = rotor.core().current_displacement_coefficients();
    let k_r = calculator.eval(frequency, conductivity, mu_r).resistance;

    // Cage phase resistances in µΩ, then the in-stack bar correction factor.
    println!("{dc:.2},{ac:.2},{k_r:.4}");
    Ok(())
}
