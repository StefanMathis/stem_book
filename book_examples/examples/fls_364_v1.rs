use std::num::NonZeroU16;

use book_examples::machines::fls_364_v1::build;
use stem_machine::prelude::*;

// ANCHOR: main
fn main() -> Result<(), stem_machine::error::Error> {
    let motor = build()?;
    let gap = motor.geometric_air_gap().get::<millimeter>();
    let effective = motor.effective_air_gap().get::<millimeter>();
    println!("Geometric air gap: {gap:.3} mm; effective air gap: {effective:.3} mm");

    let phase = NonZeroU16::new(1).unwrap();
    let leakage = motor.stator().leakage_inductance(phase);
    println!(
        "Stator phase leakage: {:.3} mH",
        leakage.eval(&[]).get::<millihenry>()
    );

    let mass = motor.mass().eval(&[]).get::<kilogram>();
    let inertia = motor.inertia().eval(&[]).get::<kilogram_square_meter>();
    println!("Mass of both assemblies: {mass:.3} kg");
    println!("Rotor moment of inertia: {inertia:.6} kg·m²");
    Ok(())
}
// ANCHOR_END: main

#[test]
fn run_quick_start() -> Result<(), stem_machine::error::Error> {
    main()
}
