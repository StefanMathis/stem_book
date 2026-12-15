use std::path::Path;

use stem_book_examples::{fls_364_v1, persistence};
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = std::env::args_os().nth(1) {
        let motor = persistence::load_yaml(Path::new(&path))?;
        let gap = motor.geometric_air_gap().get::<millimeter>();
        println!("{}: geometric air gap {gap:.3} mm", motor.name());
        return Ok(());
    }

    let motor = fls_364_v1::build()?;
    let (yaml, restored) = persistence::yaml_round_trip(&motor)?;
    println!("{yaml}");
    eprintln!("Round trip: {}", restored.name());

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("database");
    let from_database = persistence::load_from_database(&path)?;
    eprintln!("Loaded database entry: {}", from_database.name());
    Ok(())
}

#[test]
fn run_serialization() -> Result<(), Box<dyn std::error::Error>> {
    main()
}
