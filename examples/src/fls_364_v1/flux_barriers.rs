use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

use stem_machine::prelude::*;

// ANCHOR: rotor_flux_barrier
pub fn rotor_flux_barrier(ferrite: Arc<Material>) -> V1rFluxBarrier {
    let mm = Length::new::<millimeter>;
    V1rFluxBarrier {
        yoke_distance: mm(4.5),
        relief_path_air_gap_width: mm(3.5),
        relief_path_length: mm(1.33),
        relief_path_width: mm(4.0),
        opening_angle: FRAC_PI_2,
        magnet_space_width: mm(10.0),
        magnet_space_height: mm(20.0),
        glue_gap: mm(0.2),
        leakage_path_width: mm(1.0),
        magnet_material: Some(ferrite),
        cache: None,
    }
}
// ANCHOR_END: rotor_flux_barrier
