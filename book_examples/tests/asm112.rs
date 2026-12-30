use std::num::NonZeroU16;

use approxim::assert_abs_diff_eq;
use my_machines::machines::asm112;
use stem_machine::prelude::*;

#[test]
fn inspect_asynchronous_motor() -> Result<(), Box<dyn std::error::Error>> {
    let motor = asm112::build()?;
    let rotor = motor.rotor();
    assert!(!motor.is_synchronous());
    assert_eq!(rotor.slots(), 28);
    assert!(rotor.core().flux_barrier().is_none());
    // A 100 % fill factor alone doesn't tell us whether the zone includes the opening.
    let cage = rotor.winding().expect("squirrel cage");
    assert!(cage.coil_layout().includes_slot_opening());
    assert_eq!(rotor.slot_fill_factor_conductor_at(0), 1.0);
    let slot = rotor.core().slot().expect("slotted rotor");
    assert_abs_diff_eq!(slot.height().get::<millimeter>(), 17.93, epsilon = 1e-12);
    assert_abs_diff_eq!(
        motor.geometric_air_gap().get::<millimeter>(),
        0.25,
        epsilon = 1e-12
    );

    // One layer, two sides per coil and three phases: six series coils per phase.
    let stator = motor.stator().winding().expect("wound stator");
    assert!(matches!(stator.connection(), Connection::Delta));
    assert_eq!(
        stator.series_turns_per_phase_float(NonZeroU16::MIN),
        6.0 * 42.0
    );
    Ok(())
}
