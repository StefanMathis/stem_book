use std::path::Path;

use book_examples::{machines::fls_364_v1, persistence};
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = std::env::args_os().nth(1) {
        let motor = persistence::load_yaml(Path::new(&path))?;
        let gap = motor.geometric_air_gap().get::<millimeter>();
        println!("{}: geometric air gap {gap:.3} mm", motor.name());
        return Ok(());
    }

    export_and_reload()
}

fn export_and_reload() -> Result<(), Box<dyn std::error::Error>> {
    let motor = fls_364_v1::build()?;
    let (yaml, restored) = persistence::yaml_round_trip(&motor)?;
    println!("{yaml}");
    eprintln!("Round trip: {}", restored.name());

    // ANCHOR: read_database
    let mut database = persistence::database()?;
    let from_database: RotMachine = database.read("FLS-364 V1")?;
    eprintln!("Loaded database entry: {}", from_database.name());
    // ANCHOR_END: read_database
    Ok(())
}

#[test]
fn run_serialization() -> Result<(), Box<dyn std::error::Error>> {
    export_and_reload()
}
