use stem_machine::prelude::*;

// ANCHOR: stator_slot
pub fn stator_slot() -> SemiTrapezoidSlot {
    let mm = Length::new::<millimeter>;
    SemiTrapezoidWithoutSlopesBuilder {
        opening_width: mm(2.0),
        opening_height: mm(0.75),
        consider_tooth_tip_leakage: true,
        top_radius: mm(1.0),
        opening_radius: mm(0.0),
        bottom_radius: mm(0.5),
        bottom_width: mm(9.21),
        height: mm(17.75),
        slot_angle: 10.0_f64.to_radians(),
    }
    .try_into()
    .expect("valid stator slot")
}
// ANCHOR_END: stator_slot

// ANCHOR: rotor_slot
pub fn rotor_slot() -> SemiTrapezoidSlot {
    let mm = Length::new::<millimeter>;
    SemiTrapezoidWidthsAndHeightsBuilder {
        opening_width: mm(1.5),
        opening_height: mm(0.75),
        consider_tooth_tip_leakage: true,
        top_radius: mm(0.0),
        opening_radius: mm(0.0),
        bottom_radius: mm(0.0),
        bottom_width: mm(6.76),
        top_width: mm(1.5),
        bottom_side_radius: mm(0.0),
        top_side_radius: mm(0.0),
        top_side_width: mm(8.0),
        bottom_side_width: mm(6.76),
        bottom_height: mm(0.0),
        side_height: mm(5.54),
        top_height: mm(0.5),
    }
    .try_into()
    .expect("valid rotor slot")
}
// ANCHOR_END: rotor_slot
