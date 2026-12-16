use std::{fs::File, path::Path};

use dyn_quantity::serialize_with_units;
use serde_mosaic::{DatabaseManager, SerdeYaml};
use stem_machine::prelude::*;

// ANCHOR: round_trip
pub fn yaml_round_trip(motor: &RotMachine) -> Result<(String, RotMachine), serde_yaml::Error> {
    let yaml = serialize_with_units(|| serde_yaml::to_string(motor))?;
    let restored: RotMachine = serde_yaml::from_str(&yaml)?;
    Ok((yaml, restored))
}
// ANCHOR_END: round_trip

// ANCHOR: read_yaml
pub fn load_yaml(path: &Path) -> Result<RotMachine, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let motor: RotMachine = serde_yaml::from_reader(file)?;
    Ok(motor)
}
// ANCHOR_END: read_yaml

// ANCHOR: read_database
pub fn load_from_database(path: &Path) -> Result<RotMachine, Box<dyn std::error::Error>> {
    let mut database = DatabaseManager::open(path, SerdeYaml)?;
    let motor: RotMachine = database.read("FLS-364 V1")?;
    Ok(motor)
}
// ANCHOR_END: read_database
