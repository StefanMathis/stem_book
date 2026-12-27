use book_examples::{machines::hefie2, persistence};
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let motor = hefie2::build(&mut persistence::database()?)?;
    println!(
        "{}: {} stator slots, {} rotor bars",
        motor.name(),
        motor.stator().slots(),
        motor.rotor().slots()
    );
    println!(
        "Clearance: {:.3} mm",
        motor.geometric_air_gap().get::<millimeter>()
    );
    println!(
        "Rotor slot fill factor: {:.0} %",
        100.0 * motor.rotor().slot_fill_factor_conductor_at(0)
    );
    Ok(())
}
