// ANCHOR: executable
use my_machines::machines::fls_364_v1::build;
use stem_machine::prelude::*;

// ANCHOR: main
fn main() -> Result<(), stem_machine::error::Error> {
    let motor = build()?;
    let mass = motor.mass().eval(&[]).get::<kilogram>();
    println!("{}: {mass:.3} kg", motor.name());
    Ok(())
}
// ANCHOR_END: main
// ANCHOR_END: executable

#[test]
fn run_quick_start() -> Result<(), stem_machine::error::Error> {
    main()
}
