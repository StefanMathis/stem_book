use my_machines::machines::linear_spm;
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let motor = linear_spm::build()?;
    let rotor = motor.rotor();
    println!(
        "{}: {} stator winding zones, {} surface magnets",
        motor.name(),
        motor.stator().winding_zones().count(),
        rotor.num_surface_magnets()
    );
    println!(
        "Magnet shapes in cross section: {}; total magnet mass: {:.1} g",
        rotor.surface_magnets(false).count(),
        rotor.surface_magnets_mass().eval(&[]).get::<gram>()
    );
    println!(
        "Geometric air gap: {:.1} mm; core air gap: {:.1} mm; effective air gap: {:.1} mm",
        motor.geometric_air_gap().get::<millimeter>(),
        motor.core_air_gap().get::<millimeter>(),
        motor.effective_air_gap().get::<millimeter>()
    );
    Ok(())
}
