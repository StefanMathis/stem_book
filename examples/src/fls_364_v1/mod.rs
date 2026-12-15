//! FLS-364 V1 geometry and winding data adapted from the `stem_machine` example.
//! See Stefan Mathis, *Permanentmagneterregte Line-Start-Antriebe in Ferrittechnik*,
//! 2019, <https://kluedo.ub.rptu.de/frontdoor/index/index/docId/8192>.

use std::num::NonZeroU16;

pub mod assemblies;
pub mod cores;
pub mod flux_barriers;
pub mod machine;
pub mod materials;
pub mod slots;
pub mod windings;
pub mod wires;

pub use machine::build;

const POLE_PAIRS: NonZeroU16 = NonZeroU16::new(2).unwrap();
const STATOR_SLOTS: NonZeroU16 = NonZeroU16::new(36).unwrap();
const ROTOR_SLOTS: NonZeroU16 = NonZeroU16::new(28).unwrap();
