use std::sync::Arc;

use serde_mosaic::{DatabaseManager, SerdeYaml};
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut database = DatabaseManager::open("database", SerdeYaml)?;
    let rotary: Machine = database.read("FLS-364 V1")?;
    let linear: Machine = database.read("Linear SPM")?;

    let mut copper_ref_opt: Option<Arc<Material>> = None;

    for motor in [rotary, linear] {
        let mass = motor.mass().eval(&[]).get::<kilogram>();
        println!("{}: {mass:.3} kg", motor.name());

        // Assert that copper instances are shared by comparing their memory addresses.
        for wdg in motor
            .stator()
            .winding()
            .iter()
            .chain(motor.rotor().winding().iter())
        {
            let wire_mat = wdg
                .wire_at(Zone { slot: 0, layer: 0 })
                .expect("not empty")
                .material_arc();
            if let Some(copper_ref) = copper_ref_opt.as_ref() {
                assert!(Arc::ptr_eq(&wire_mat, copper_ref));
            } else {
                copper_ref_opt = Some(wire_mat);
            }
        }
    }
    Ok(())
}
