//! An alternative description of the FLS-364 V1 rotor slot for the Slots chapter.

use stem_machine::prelude::*;

// The reader adds the Serde attributes in the deserialization chapter.
// ANCHOR: custom_slot_derive
#[derive(serde::Serialize, serde::Deserialize)]
// ANCHOR_END: custom_slot_derive
// ANCHOR: custom_slot
#[derive(Clone, Debug)]
pub struct CustomRotorSlot;
// ANCHOR_END: custom_slot

// ANCHOR: custom_slot_registration
#[typetag::serde]
// ANCHOR_END: custom_slot_registration
// ANCHOR: custom_slot_impl
impl Slot for CustomRotorSlot {
    fn opening_width(&self) -> Length {
        Length::new::<millimeter>(1.5)
    }

    fn opening_height(&self) -> Length {
        Length::new::<millimeter>(0.75)
    }

    fn outline(&self) -> std::borrow::Cow<'_, Polysegment> {
        let points_mm = [
            [-0.75, 0.00], // Point 1
            [-0.75, 0.75],
            [-4.00, 1.25],
            [-3.38, 6.79],
            [3.38, 6.79],
            [4.00, 1.25],
            [0.75, 0.75],
            [0.75, 0.00], // Point 8
        ];
        let points_m = points_mm.map(|[x, y]| [x * 1e-3, y * 1e-3]);
        std::borrow::Cow::Owned(Polysegment::from_points(&points_m))
    }
}
// ANCHOR_END: custom_slot_impl
