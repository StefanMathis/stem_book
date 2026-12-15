// ANCHOR: quick_start
use std::num::NonZeroU16;

use stem_book_examples::fls_364_v1;
use stem_machine::prelude::*;

fn main() -> Result<(), stem_machine::error::Error> {
    let motor = fls_364_v1::build()?;
    let gap = motor.geometric_air_gap().get::<millimeter>();
    let effective = motor.effective_air_gap().get::<millimeter>();
    println!("Geometric air gap: {gap:.3} mm; effective air gap: {effective:.3} mm");

    // ANCHOR: resistance
    let phase = NonZeroU16::new(1).unwrap();
    let resistance = motor.stator().resistance(phase);
    for celsius in [20.0, 120.0] {
        let temperature = ThermodynamicTemperature::new::<degree_celsius>(celsius);
        let ohms = resistance.eval(&[temperature.into()]).get::<ohm>();
        println!("Stator phase resistance at {celsius} °C: {ohms:.4} Ω");
    }
    // ANCHOR_END: resistance

    let mass = motor.mass().eval(&[]).get::<kilogram>();
    let inertia = motor.inertia().eval(&[]).get::<kilogram_square_meter>();
    println!("Mass of both assemblies: {mass:.3} kg");
    println!("Rotor moment of inertia: {inertia:.6} kg·m²");
    Ok(())
}
// ANCHOR_END: quick_start

#[test]
fn run_quick_start() -> Result<(), stem_machine::error::Error> {
    main()
}
