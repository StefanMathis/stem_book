use std::sync::Arc;

use stem_machine::prelude::*;

// ANCHOR: stator_wire
pub fn stator_wire(copper: Arc<Material>) -> StrandedWire {
    let mm = Length::new::<millimeter>;
    let group = |diameter, insulation, count: usize| WireGroup {
        wire: Arc::new(
            RoundWire::new(Arc::clone(&copper), mm(diameter), mm(0.0), mm(insulation))
                .expect("valid round wire"),
        ),
        num_wires: count.try_into().expect("nonzero strand count"),
    };
    let groups = vec![group(0.67, 0.05025, 2), group(0.71, 0.05325, 3)];
    StrandedWire::new(groups).expect("valid stranded wire")
}
// ANCHOR_END: stator_wire

// ANCHOR: rotor_bar
pub fn rotor_bar(copper: Arc<Material>) -> RectangularWire {
    let mm = Length::new::<millimeter>;
    RectangularWire::new(copper, mm(5.5), mm(6.7), mm(0.0)).expect("valid rotor bar")
}
// ANCHOR_END: rotor_bar
