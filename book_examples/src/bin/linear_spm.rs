use my_machines::machines::linear_spm;
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let motor = linear_spm::build()?;
    println!(
        "{}: {} stator winding zones, {} surface magnets",
        motor.name(),
        motor.stator().winding_zones().count(),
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
