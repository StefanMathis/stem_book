use std::fs::File;

use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args_os().skip(1) {
        let file = File::open(path)?;
        let motor: Machine = serde_yaml::from_reader(file)?;
        let mass = motor.mass().eval(&[]).get::<kilogram>();
        println!("{}: {mass:.3} kg", motor.name());
    }
    Ok(())
}
