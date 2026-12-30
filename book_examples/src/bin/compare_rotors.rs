use std::num::NonZeroU16;

use my_machines::machines::{asm112, fls_364_v1};
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
    for motor in [fls_364_v1::build()?, asm112::build()?] {
        let rotor = motor.rotor();

        // A: Use the actual bar material.
        let cage = rotor.winding().expect("squirrel cage");
        let bar = cage.wire_at(Zone { slot: 0, layer: 0 }).expect("first bar");
        let material = bar.material();

        // B: Assume copper for both slot profiles.
        // let material = my_machines::materials::copper();

        let conditions = [temperature.into()];
        let conductivity = 1.0 / material.electrical_resistivity().eval(&conditions);
        let mu_r = material.relative_permeability().eval(&conditions);
        let mut calculator = rotor.core().current_displacement_coefficients();

        let phase = NonZeroU16::new(1).expect("not zero");
        let resistance = rotor.resistance(phase);
        let r = |frequency: Frequency| {
            resistance
                .eval(&[temperature.into(), frequency.into()])
                .get::<microohm>()
        };
        let dc = r(Frequency::new::<hertz>(0.0));
        println!("{} at 20 °C", motor.name());
        for hz in [0.0, 50.0, 300.0] {
            let frequency = Frequency::new::<hertz>(hz);
            let ac = r(frequency);
            let k_r = calculator.eval(frequency, conductivity, mu_r).resistance;
            println!(
                "{hz:3} Hz  {ac:6.2} µΩ  R/R_DC = {:.2}  k_r = {k_r:.2}",
                ac / dc
            );
        }
    }
    Ok(())
}
