use book_examples::{machines::linear_spm, persistence};
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut database = persistence::database()?;
    let motor = linear_spm::build(&mut database)?;
    println!(
        "{}: {} stator winding zones, {} surface magnets",
        motor.name(),
        motor.stator().slots(),
        motor.rotor().num_surface_magnets()
    );
    println!(
        "Geometric air gap: {:.1} mm; core air gap: {:.1} mm; effective air gap: {:.1} mm",
        motor.geometric_air_gap().get::<millimeter>(),
        motor.core_air_gap().get::<millimeter>(),
        motor.effective_air_gap().get::<millimeter>()
    );
    Ok(())
}
