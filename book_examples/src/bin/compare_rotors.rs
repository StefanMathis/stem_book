use std::num::NonZeroU16;

use my_machines::machines::{fls_364_v1, hefie2};
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
    for motor in [fls_364_v1::build()?, hefie2::build()?] {
        let resistance = motor.rotor().resistance(NonZeroU16::MIN);
        let r = |hz| {
            let frequency = Frequency::new::<hertz>(hz);
            resistance
                .eval(&[temperature.into(), frequency.into()])
                .get::<microohm>()
        };
        let dc = r(0.0);
        println!("{} at 20 °C", motor.name());
        for hz in [0.0, 50.0, 300.0] {
            let ac = r(hz);
            println!("{hz:3} Hz  {ac:6.2} µΩ  R/R_DC = {:.2}", ac / dc);
        }
    }
    Ok(())
}
