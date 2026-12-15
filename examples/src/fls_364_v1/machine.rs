use stem_machine::{error::Error, prelude::*};

use super::assemblies::build_assemblies;

// ANCHOR: machine
pub fn build() -> Result<RotMachine, Error> {
    let (stator, rotor) = build_assemblies()?;
    RotMachine::new("FLS-364 V1".into(), stator, rotor)
}
// ANCHOR_END: machine
