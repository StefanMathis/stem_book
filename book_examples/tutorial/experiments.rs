//! Optional replacements for the tutorial's `main`. The book build runs
//! each replacement with the cumulative construction code for its page.

use my_machines::machines::fls_364_v1::{custom_slot::CustomRotorSlot, *};
use my_machines::materials::*;
use stem_machine::prelude::*;

mod material {
    use super::*;

    // ANCHOR: copper_resistivity
    fn main() {
        let copper_const = copper_const();
        let copper = copper();

        for temp in [20.0, 120.0] {
            let temperature = ThermodynamicTemperature::new::<degree_celsius>(temp);

            let resistivity = copper_const
                .electrical_resistivity()
                .eval(&[temperature.into()])
                .get::<ohm_meter>();
            println!("Resistivity of copper_const at {temp} °C: {resistivity:.4e} Ω·m");

            let resistivity = copper
                .electrical_resistivity()
                .eval(&[temperature.into()])
                .get::<ohm_meter>();
            println!("Resistivity of copper at {temp} °C: {resistivity:.4e} Ω·m");
        }
    }
    // ANCHOR_END: copper_resistivity
}

mod magnet {
    use super::*;

    // ANCHOR: compare_remanence
    fn main() {
        let linear = ferrite_remanence();
        let magnet = nmf_12j();
        for temp in [20.0, 120.0, 650.0] {
            let temperature = ThermodynamicTemperature::new::<degree_celsius>(temp);
            let inputs = [temperature.into()];
            let raw = linear.eval(&inputs).get::<tesla>();
            let clamped = magnet.remanence().eval(&inputs).get::<tesla>();
            println!("{temp} °C: linear {raw:.4} T, clamped {clamped:.4} T");
        }
    }
    // ANCHOR_END: compare_remanence
}

mod steel {
    use super::*;

    // ANCHOR: iron_losses
    fn main() {
        let steel = m270_50a();
        let peak = MagneticFluxDensity::new::<tesla>(1.5);
        for f in [50.0, 100.0] {
            let frequency = Frequency::new::<hertz>(f);
            let loss = steel.iron_losses().eval(&[peak.into(), frequency.into()]);
            println!("{f} Hz: {:.4} W/kg", loss.get::<watt_per_kilogram>());
        }

        let loss = steel.iron_losses().eval(&[peak.into()]);
        println!(
            "Frequency omitted: {:.4} W/kg",
            loss.get::<watt_per_kilogram>()
        );
    }
    // ANCHOR_END: iron_losses
}

mod slots {
    use super::*;

    // ANCHOR: slot_area
    fn main() {
        let slot = stator_slot();
        let area = slot.area().get::<square_millimeter>();
        let winding_area = slot.winding_area().get::<square_millimeter>();
        println!("Stator slot: {area:.2} mm², of which {winding_area:.2} mm² is winding area");
    }
    // ANCHOR_END: slot_area
}

mod custom_slot {
    use super::*;

    // ANCHOR: slot_leakage
    fn main() {
        let predefined = rotor_slot();
        let custom = CustomRotorSlot;

        // One layer in the slot
        let layout = CoilLayout::Single;

        println!(
            "Predefined slot: {:.6}",
            predefined.self_inductance_leakage_coefficient(0, &layout)
        );
        println!(
            "Custom slot:     {:.6}",
            custom.self_inductance_leakage_coefficient(0, &layout)
        );
    }
    // ANCHOR_END: slot_leakage
}

mod custom_core {
    use super::*;
    use std::sync::Arc;

    // ANCHOR: custom_core
    fn main() {
        let predefined = rotor_core(m270_50a(), nmf_12j(), Arc::new(rotor_slot()));
        let custom = rotor_core(m270_50a(), nmf_12j(), Arc::new(CustomRotorSlot));

        for core in [predefined, custom] {
            let mass = core.mass().eval(&[]).get::<kilogram>();
            println!("Rotor core mass: {mass:.3} kg");
        }
    }
    // ANCHOR_END: custom_core
}

mod winding_zones {
    use super::*;

    // ANCHOR: winding_zones
    fn main() {
        let core = stator_core(m270_50a());
        for layout in [CoilLayout::Single, CoilLayout::DoubleVertical] {
            for layer in 0..layout.layers().get() {
                let contour = core
                    .winding_zone_at(&layout, Zone::new(0, layer))
                    .expect("layer in the first slot");
                let area = Area::new::<square_meter>(contour.area()).get::<square_millimeter>();
                println!("{layout:?}, layer {layer}: {area:.2} mm²");
            }
        }
    }
    // ANCHOR_END: winding_zones
}

mod interior_magnets {
    use super::*;
    use std::sync::Arc;

    // ANCHOR: interior_magnets
    fn main() {
        let core = rotor_core(m270_50a(), nmf_12j(), Arc::new(rotor_slot()));
        let mass = core.interior_magnets_mass().eval(&[]).get::<kilogram>();
        println!("Total magnet mass: {mass:.4} kg");

        // One magnet assembly for this particular flux barrier.
        assert_eq!(core.interior_magnet_assemblies().len(), 1);

        // The magnet assembly consists of two magnets per pole
        assert_eq!(core.interior_magnet_assemblies()[0].num_magnets().get(), 2);

        // Calculate the magnetomotive force of a single magnet.
        let magnet = core.interior_magnet_assemblies()[0].magnet();
        for temp in [20.0, 120.0] {
            let temperature = ThermodynamicTemperature::new::<degree_celsius>(temp);
            let mmf = magnet.magnetomotive_force(&[temperature.into()]);
            println!("One magnet at {temp} °C: {:.2} A", mmf.get::<ampere>());
        }

        // Assert that the magnet is a block magnet.
        let magnet = magnet as &dyn std::any::Any;
        assert!(magnet.downcast_ref::<BlockMagnet>().is_some());
    }
    // ANCHOR_END: interior_magnets
}

mod wires {
    use super::*;

    // ANCHOR: wire_resistance
    fn main() {
        let wire = stator_wire(copper());
        let zone = stator_slot().winding_area();
        let turns = NonZeroUsize::new(30).expect("not zero");
        let length = Length::new::<meter>(1.0);

        let bare = wire.effective_conductor_area(zone, turns); // A_Cu
        let overall = wire.effective_overall_area(zone, turns);
        println!("Copper: {:.4} mm²", bare.get::<square_millimeter>());
        let insulated = overall.get::<square_millimeter>();
        println!("Including insulation: {insulated:.4} mm²");

        // Fill factor: k_Cu = zone / turns * A_Cu.
        let conductor_fill = wire.slot_fill_factor_conductor(zone, turns);
        let overall_fill = wire.slot_fill_factor_overall(zone, turns);
        println!("Conductor fill factor: {conductor_fill:.8}");
        println!("Overall fill factor: {overall_fill:.8}");

        // R(T) = ρ(T) · l / A_Cu, where ρ(T) is the
        // temperature-dependent electrical resistivity of copper.
        let resistance = wire.resistance(length, zone, turns);
        for temp in [20.0, 120.0] {
            let temperature = ThermodynamicTemperature::new::<degree_celsius>(temp);
            let r = resistance.eval(&[temperature.into()]).get::<milliohm>();
            println!("Resistance at {temp} °C: {r:.4} mΩ");
        }
    }
    // ANCHOR_END: wire_resistance
}

mod compare_wires {
    use super::*;

    // ANCHOR: compare_wires
    fn main() {
        let zone = stator_slot().winding_area();
        let turns = NonZeroUsize::new(30).expect("not zero");
        let length = Length::new::<meter>(1.0);
        let stranded = stator_wire(copper()).resistance(length, zone, turns);
        let sff = stator_wire_sff(copper()).resistance(length, zone, turns);

        for temp in [20.0, 120.0] {
            let temperature = ThermodynamicTemperature::new::<degree_celsius>(temp);
            let inputs = [temperature.into()];
            let a = stranded.eval(&inputs).get::<milliohm>();
            let b = sff.eval(&inputs).get::<milliohm>();
            println!("{temp} °C: StrandedWire {a:.4} mΩ, SffWire {b:.4} mΩ");
        }
    }
    // ANCHOR_END: compare_wires
}

mod rotor_wire {
    use super::*;

    // ANCHOR: bar_area
    fn main() {
        let bar = rotor_bar(copper());
        let conductor_area = bar.conductor_area().get::<square_millimeter>();
        let overall_area = bar.overall_area().get::<square_millimeter>();
        println!("Rotor bar: {conductor_area:.2} mm² of copper, {overall_area:.2} mm² overall");
    }
    // ANCHOR_END: bar_area
}

mod windings {
    use super::*;

    // ANCHOR: winding_table
    fn main() {
        let winding = stator_layout(36);
        println!("{}", winding.winding_table(false));
    }
    // ANCHOR_END: winding_table
}

mod compare_layouts {
    use super::*;

    // ANCHOR: compare_layouts
    fn main() {
        let phase = NonZeroU16::new(1).expect("not zero");
        for (index, slots) in [36, 30].into_iter().enumerate() {
            if index > 0 {
                println!();
            }
            let winding = stator_layout(slots);
            let working = SpatialOrder::Electrical(1);
            let reference = winding.relative_mmf_amplitude(phase, working);
            println!("{slots} slots: order, winding factor, relative MMF");
            for harmonic in winding.harmonics() {
                let order = harmonic.spatial_order;
                let nu = order.to_mechanical(winding.pole_pairs());
                if nu > 14 {
                    break;
                }
                let factor = winding.winding_factor(phase, order);
                let amplitude = winding.relative_mmf_amplitude(phase, order);
                println!(
                    "{nu:2}  {factor:.4}  {:6.2}%",
                    100.0 * amplitude / reference
                );
            }
        }
    }
    // ANCHOR_END: compare_layouts
}

mod phase_resistance {
    use super::*;
    use std::sync::Arc;

    // ANCHOR: phase_resistance
    fn main() {
        let core = stator_core(m270_50a());
        let mut winding = stator_winding(copper());
        let phase = NonZeroU16::new(1).expect("not zero");
        let stranded = winding.resistance(core.as_core_ref(), phase);

        winding.set_wire(Arc::new(stator_wire_sff(copper())));
        let sff = winding.resistance(core.as_core_ref(), phase);

        for temp in [20.0, 120.0] {
            let temperature = ThermodynamicTemperature::new::<degree_celsius>(temp);
            let inputs = [temperature.into()];
            let a = stranded.eval(&inputs).get::<ohm>();
            let b = sff.eval(&inputs).get::<ohm>();
            println!("{temp} °C: StrandedWire {a:.4} Ω, SffWire {b:.4} Ω");
        }
    }
    // ANCHOR_END: phase_resistance
}

mod current_displacement {
    use super::*;
    use std::sync::Arc;

    // ANCHOR: current_displacement
    fn main() {
        let core = rotor_core(m270_50a(), nmf_12j(), Arc::new(rotor_slot()));
        let core_ref = core.as_core_ref();
        let cage = rotor_winding(copper());
        let phase = NonZeroU16::new(1).expect("not zero");
        let effective_air_gap = Length::new::<millimeter>(0.683);
        let resistance: VarQuantity<ElectricalResistance> = cage.resistance(core_ref, phase);
        let inductance: VarQuantity<Inductance> =
            cage.slot_leakage_inductance(core_ref, phase, effective_air_gap);

        for temp in [20.0, 120.0] {
            let temperature = ThermodynamicTemperature::new::<degree_celsius>(temp);
            for hz in [0.0, 50.0, 75.0, 300.0] {
                let frequency = Frequency::new::<hertz>(hz);
                let inputs = [temperature.into(), frequency.into()];
                let r = resistance.eval(&inputs).get::<microohm>();
                let l = inductance.eval(&inputs).get::<nanohenry>();
                println!("{temp:3} °C  {hz:3} Hz  {r:6.2} µΩ  {l:6.2} nH");
            }
        }
    }
    // ANCHOR_END: current_displacement
}

mod assembly_resistance {
    use super::*;

    // ANCHOR: assembly_resistance
    fn main() -> Result<(), stem_machine::error::Error> {
        let stator = stator(m270_50a(), copper())?;
        let phase = NonZeroU16::new(1).expect("not zero");
        let resistance = stator.resistance(phase);
        for temp in [20.0, 120.0] {
            let temperature = ThermodynamicTemperature::new::<degree_celsius>(temp);
            let r = resistance.eval(&[temperature.into()]).get::<ohm>();
            println!("{temp} °C: {r:.4} Ω");
        }
        Ok(())
    }
    // ANCHOR_END: assembly_resistance
}

mod air_gaps {
    use super::*;
    use std::sync::Arc;

    // ANCHOR: air_gaps
    fn main() -> Result<(), stem_machine::error::Error> {
        let steel = m270_50a();
        let copper = copper();
        let mut stator = stator(Arc::clone(&steel), Arc::clone(&copper))?;
        let mut rotor = rotor(steel, copper, nmf_12j())?;

        let geometric_air_gap = stator.air_gap_radius() - rotor.air_gap_radius();
        let core_air_gap = stator.core().air_gap_radius() - rotor.core().air_gap_radius();
        stator.set_core_air_gap(core_air_gap)?;
        rotor.set_core_air_gap(core_air_gap)?;

        // Values are >= 1 by definition
        let k_s = stator.carter_factor();
        let k_r = rotor.carter_factor();
        let effective_air_gap = core_air_gap * k_s * k_r;

        // The effective air gap must be positive.
        stator.set_effective_air_gap(effective_air_gap)?;
        rotor.set_effective_air_gap(effective_air_gap)?;

        println!(
            "Geometric air gap: {:.3} mm",
            geometric_air_gap.get::<millimeter>()
        );
        println!("Core air gap: {:.3} mm", core_air_gap.get::<millimeter>());
        println!("Carter factors: stator {k_s:.4}, rotor {k_r:.4}");
        println!(
            "Effective air gap: {:.3} mm",
            effective_air_gap.get::<millimeter>()
        );

        let phase = NonZeroU16::new(1).expect("not zero");
        let leakage = rotor.slot_leakage_inductance(phase);
        let temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
        let frequency = Frequency::new::<hertz>(300.0);
        let l = leakage.eval(&[temperature.into(), frequency.into()]);
        println!(
            "Rotor slot leakage at 20 °C and 300 Hz: {:.2} nH",
            l.get::<nanohenry>()
        );
        Ok(())
    }
    // ANCHOR_END: air_gaps
}

mod assembly_roles {
    use super::*;

    // ANCHOR: assembly_roles
    fn main() -> Result<(), stem_machine::error::Error> {
        let steel = m270_50a();
        let copper = copper();
        let outer = stator(steel.clone(), copper.clone())?;
        let inner = rotor(steel, copper, nmf_12j())?;

        if let Err(error) = RotMachine::new("Two stators".into(), outer.clone(), outer.clone()) {
            println!("{error}");
        }

        println!("Before: outer.is_stator() = {}", outer.is_stator());
        let reversed = RotMachine::new("External rotor".into(), inner, outer)?;
        let outer = reversed.rotor();
        println!("After:  outer.is_stator() = {}", outer.is_stator());
        println!("Stator slots: {}", reversed.stator().slots());
        println!("Rotor slots: {}", reversed.rotor().slots());
        Ok(())
    }
    // ANCHOR_END: assembly_roles
}

mod automatic_air_gaps {
    use super::*;
    use std::num::NonZeroU16;

    // ANCHOR: automatic_air_gaps
    fn main() -> Result<(), stem_machine::error::Error> {
        fn print_gaps(name: &str, assembly: &RotAssembly) {
            let core_air_gap = assembly.core_air_gap().get::<millimeter>();
            let effective_air_gap = assembly.effective_air_gap().get::<millimeter>();
            println!(
                "{name:<18} core air gap {core_air_gap:5.3} mm, \
                 effective air gap {effective_air_gap:5.3} mm"
            );
        }

        let steel = m270_50a();
        let copper = copper();
        let stator = stator(steel.clone(), copper.clone())?;
        let rotor = rotor(steel, copper, nmf_12j())?;
        print_gaps("Standalone stator:", &stator);
        print_gaps("Standalone rotor:", &rotor);

        let motor = RotMachine::new("FLS-364 V1".into(), stator, rotor)?;
        print_gaps("Assembled stator:", motor.stator());
        print_gaps("Assembled rotor:", motor.rotor());
        let geometric_air_gap = motor.geometric_air_gap().get::<millimeter>();
        println!("Geometric air gap: {geometric_air_gap:.3} mm");

        let phase = NonZeroU16::new(1).expect("not zero");
        let leakage = motor.rotor().slot_leakage_inductance(phase);
        let temperature = ThermodynamicTemperature::new::<degree_celsius>(20.0);
        let frequency = Frequency::new::<hertz>(300.0);
        let l = leakage.eval(&[temperature.into(), frequency.into()]);
        println!("Rotor slot leakage: {:.2} nH", l.get::<nanohenry>());
        Ok(())
    }
    // ANCHOR_END: automatic_air_gaps
}

mod cross_sections {
    use super::*;

    // ANCHOR: cross_sections
    fn main() -> Result<(), Box<dyn std::error::Error>> {
        use cairo_viewport::{SideLength, Viewport, cairo};

        let motor = build()?;
        let magnet = motor
            .rotor()
            .components()
            .filter_map(|component| match component {
                AssemblyComponent::InteriorMagnet(m) if m.pole == 2 => Some(m),
                _ => None,
            })
            .nth(1)
            .expect("second magnet of the third pole");
        let [x, y] = magnet.shape.centroid();
        println!("Centroid: ({:.2}, {:.2}) mm", x * 1000.0, y * 1000.0);

        // Fit the entire machine into the viewport, leaving a small margin.
        let mut bounds = motor.bounding_box();
        bounds.scale(1.1);
        let view = Viewport::from_bounding_box(&bounds, SideLength::Long(800));

        // Colour the stator winding zones by phase and indicate current directions.
        let stator_zones = ZoneDrawablesConfig::new(
            ZoneBackgroundColor::Phase,
            ZoneCenterConfig::Arrow(ZoneArrowConfig::new(false, 0.8, None)),
            true,
        );
        let rotor_zones =
            ZoneDrawablesConfig::new(ZoneBackgroundColor::Default, ZoneCenterConfig::None, true);

        // Draw both assemblies on a white background.
        let draw = |cr: &cairo::Context| -> Result<(), cairo::Error> {
            cr.set_source_rgb(1.0, 1.0, 1.0);
            cr.paint()?;
            for part in motor.stator().drawables(&stator_zones, true) {
                part.draw(cr)?;
            }
            for part in motor.rotor().drawables(&rotor_zones, true) {
                part.draw(cr)?;
            }
            Ok(())
        };
        view.write_to_file("fls_364_v1.svg", draw)?;

        view.write_to_file("selected_magnet.svg", |cr| {
            draw(cr)?;
            let mut overlay = magnet.as_drawable();
            overlay.style.background_color = Color::new(1.0, 0.85, 0.0, 1.0);
            overlay.style.line_width = 3.0;
            overlay.draw(cr)
        })?;
        Ok(())
    }
    // ANCHOR_END: cross_sections
}
