use std::sync::Arc;

use stem_machine::{error::Error, prelude::*};

use super::cores::{rotor_core, stator_core};
use super::materials::{copper, electrical_steel, ferrite};
use super::windings::{rotor_winding, stator_winding};

// ANCHOR: assemblies
pub fn build_assemblies() -> Result<(RotAssembly, RotAssembly), Error> {
    let steel = electrical_steel();
    let copper = copper();

    let stator = RotAssembly::new(
        stator_core(Arc::clone(&steel)),
        Some(Arc::new(stator_winding(Arc::clone(&copper)))),
        None, // No surface magnets
        None, // No sleeve
    )?;
    let rotor = RotAssembly::new(
        rotor_core(steel, ferrite()),
        Some(Arc::new(rotor_winding(copper))),
        None, // The interior magnets are part of the rotor core
        None,
    )?;
    Ok((stator, rotor))
}
// ANCHOR_END: assemblies
