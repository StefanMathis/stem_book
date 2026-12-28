mod graphs;

use std::{fs, io::Write, num::NonZeroU16, path::Path};

use cairo_viewport::{BoundingBox, SideLength, Viewport, bounding_box::ToBoundingBox, cairo};
use stem_machine::prelude::*;
use stem_machine::stem_slot::SLOT_STYLE;

use crate::machines::fls_364_v1::custom_slot::CustomRotorSlot;
use crate::persistence;

/// Draw both assemblies in the machine's common coordinate system.
pub fn plot_machine(motor: &impl MachineExt, path: &Path) -> Result<(), cairo_viewport::Error> {
    let viewport = padded_viewport(motor.bounding_box(), 800);
    write_figure(&viewport, path, |cr| draw_machine(motor, cr))
}

fn draw_machine(motor: &impl MachineExt, cr: &cairo::Context) -> Result<(), cairo::Error> {
    let (stator_zones, rotor_zones) = winding_zones();
    for drawable in motor.stator().drawables(&stator_zones, true) {
        drawable.draw(cr)?;
    }
    for drawable in motor.rotor().drawables(&rotor_zones, true) {
        drawable.draw(cr)?;
    }
    Ok(())
}

/// Export the MEAS-Servo views and phase 1 data for the introduction.
pub fn plot_meas_servo(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(dir)?;
    let mut database = persistence::database()?;
    let motor: RotMachine = database.read("MEAS-Servo")?;
    // An obsolete YAML key can silently leave the optional magnets out.
    if motor.rotor().num_surface_magnets() != 10 * 3 * 3 {
        return Err("expected three tangential and three axial magnets per MEAS-Servo pole".into());
    }
    let stator = motor.stator();
    let winding = stator.winding().ok_or("MEAS-Servo has no stator winding")?;

    let coils = CoilDrawablesConfig::from(stator.core());
    let layout = padded_viewport(coils.bounding_box(winding), 1000);
    write_figure(&layout, &dir.join("meas_servo_winding.svg"), |cr| {
        for (mut drawable, kind) in winding.coil_drawables(&coils) {
            // Emphasize the coils at book width without thickening the arrows.
            match kind {
                DrawableKind::Coil(_) => drawable.style.line_width = 5.0,
                DrawableKind::Annotation(_) => continue,
                _ => {}
            }
            drawable.draw(cr)?;
        }
        Ok(())
    })?;

    let viewport = padded_viewport(motor.bounding_box(), 800);
    let (stator_zones, _) = winding_zones();
    write_figure(&viewport, &dir.join("meas_servo_stator.svg"), |cr| {
        for drawable in stator.drawables(&stator_zones, true) {
            drawable.draw(cr)?;
        }
        Ok(())
    })?;
    plot_machine(&motor, &dir.join("meas_servo_motor.svg"))?;

    let phase = NonZeroU16::MIN;
    let mut factors = fs::File::create(dir.join("meas_servo_factors.csv"))?;
    writeln!(factors, "mechanical_order,winding_factor")?;
    for order in (1..12).step_by(2) {
        let factor = winding.winding_factor(phase, SpatialOrder::Mechanical(order));
        writeln!(factors, "{order},{factor}")?;
    }

    let mut properties = fs::File::create(dir.join("meas_servo_stator.csv"))?;
    writeln!(
        properties,
        "temperature_celsius,resistance_ohm,slot_leakage_mh"
    )?;
    let r = stator.resistance(phase);
    let leakage = stator.slot_leakage_inductance(phase);
    for t in (20..=120).step_by(20) {
        let temperature = ThermodynamicTemperature::new::<degree_celsius>(f64::from(t));
        let inputs = [temperature.into()];
        let value = r.eval(&inputs).get::<ohm>();
        let inductance = leakage.eval(&inputs).get::<millihenry>();
        writeln!(properties, "{t},{value},{inductance}")?;
    }
    Ok(())
}

/// Generate the FLS-364 V1 figures used in the book.
pub fn plot_fls_364_v1(motor: &RotMachine, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(dir)?;
    graphs::steel(motor.stator().core().material(), dir)?;
    // Keep the core and assembly figures at the same scale as the full motor.
    let viewport = padded_viewport(motor.bounding_box(), 800);
    let (stator_zones, rotor_zones) = winding_zones();

    plot_machine(motor, &dir.join("fls_364_v1.svg"))?;

    let stator_slot = motor
        .stator()
        .core()
        .slot()
        .ok_or("stator core has no slot profile")?;
    let rotor_slot = motor
        .rotor()
        .core()
        .slot()
        .ok_or("rotor core has no slot profile")?;
    let stator_slot = DrawableCow::new(
        Contour::from(stator_slot.outline().into_owned()),
        SLOT_STYLE,
    );
    let rotor_slot = DrawableCow::new(Contour::from(rotor_slot.outline().into_owned()), SLOT_STYLE);
    let slot_bounds = stator_slot.bounding_box().union(&rotor_slot.bounding_box());
    let slot_viewport = padded_viewport(slot_bounds, 400);
    write_figure(&slot_viewport, &dir.join("stator_slot.svg"), |cr| {
        stator_slot.draw(cr)
    })?;
    write_figure(&slot_viewport, &dir.join("rotor_slot.svg"), |cr| {
        rotor_slot.draw(cr)
    })?;
    plot_custom_slot(dir)?;
    plot_flux_barrier(motor.rotor().core(), dir)?;
    plot_winding_zones(motor, dir)?;
    plot_wires(dir)?;
    plot_stator_layouts(dir)?;
    draw_current_displacement(dir)?;
    graphs::current_displacement(motor, dir)?;

    for (name, assembly, zones) in [
        ("stator", motor.stator(), &stator_zones),
        ("rotor", motor.rotor(), &rotor_zones),
    ] {
        let core = assembly.core().drawable();
        write_figure(&viewport, &dir.join(format!("{name}_core.svg")), |cr| {
            core.draw(cr)
        })?;
        write_figure(&viewport, &dir.join(format!("{name}_assembly.svg")), |cr| {
            for drawable in assembly.drawables(zones, true) {
                drawable.draw(cr)?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

fn plot_stator_layouts(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use crate::machines::fls_364_v1::stator_layout;

    let stator = stator_layout(36);
    let alternative = stator_layout(30);
    let coils = CoilDrawablesConfig {
        axial_length: 10.0,
        line_width: 3.0,
        font_size: 16.0,
        ..Default::default()
    };
    for (name, winding) in [
        ("stator_winding.svg", &stator),
        ("stator_winding_30.svg", &alternative),
    ] {
        let layout = padded_viewport(coils.bounding_box(winding), 1200);
        write_figure(&layout, &dir.join(name), |cr| {
            for (drawable, _) in winding.coil_drawables(&coils) {
                drawable.draw(cr)?;
            }
            Ok(())
        })?;
    }

    graphs::stator_harmonics(&stator, &alternative, dir)
}

fn plot_wires(dir: &Path) -> Result<(), cairo_viewport::Error> {
    // Separate scales in mm so the insulation remains visible at book width.
    let strands = Viewport::from_bounding_box(
        &BoundingBox::new(-1.4, 1.4, -1.05, 1.05),
        SideLength::Width(480),
    );
    write_figure(&strands, &dir.join("stator_wire.svg"), |cr| {
        // Two smaller strands rest in the gaps between the three larger ones.
        let small = 0.67 / 2.0;
        let large = 0.71 / 2.0;
        let small_outer: f64 = small + 0.05025;
        let large_outer: f64 = large + 0.05325;
        let rise = ((small_outer + large_outer).powi(2) - large_outer.powi(2)).sqrt();
        let top = [-large_outer, large_outer];
        let bottom = [-2.0 * large_outer, 0.0, 2.0 * large_outer];
        for (xs, y, radius, insulated) in [
            (&top[..], -rise / 2.0, small, small_outer),
            (&bottom[..], rise / 2.0, large, large_outer),
        ] {
            for &x in xs {
                cr.set_source_rgb(0.12, 0.34, 0.48);
                cr.arc(x, y, insulated, 0.0, std::f64::consts::TAU);
                cr.fill()?;
                cr.set_source_rgb(0.83, 0.42, 0.19);
                cr.arc(x, y, radius, 0.0, std::f64::consts::TAU);
                cr.fill()?;
            }
        }
        Ok(())
    })?;

    let bar = Viewport::from_bounding_box(
        &BoundingBox::new(-4.4, 4.4, -3.3, 3.3),
        SideLength::Width(480),
    );
    write_figure(&bar, &dir.join("rotor_bar.svg"), |cr| {
        cr.set_source_rgb(0.83, 0.42, 0.19);
        cr.rectangle(-3.35, -2.75, 6.7, 5.5);
        cr.fill()
    })
}

fn plot_winding_zones(motor: &RotMachine, dir: &Path) -> Result<(), cairo_viewport::Error> {
    let stator = motor.stator().core();
    // Centre a slot on the vertical axis and show its two neighbours on the
    // lower side of the stator bore, so the slots open towards the bottom.
    let viewport = Viewport::from_bounding_box(
        &BoundingBox::new(-0.0175, 0.0175, -0.076, -0.050),
        SideLength::Long(500),
    );
    for (name, layout) in [
        ("stator_single", CoilLayout::Single),
        ("stator_double", CoilLayout::DoubleVertical),
    ] {
        write_figure(&viewport, &dir.join(format!("{name}.svg")), |cr| {
            cr.rotate(stator.first_slot_offset() / f64::from(stator.pole_pairs().get()));
            stator.drawable().draw(cr)?;
            for zone in stator.winding_zones(&layout) {
                let mut style = SLOT_STYLE;
                if zone.zone.layer == 1 {
                    style.background_color = Color {
                        r: 0.25,
                        g: 0.65,
                        b: 0.85,
                        a: 1.0,
                    };
                }
                zone.into_drawable_with_style(style).draw(cr)?;
            }
            Ok(())
        })?;
    }

    // Show one pole with the same orientation as the flux barrier on its own.
    let rotor = motor.rotor().core();
    let viewport = Viewport::from_bounding_box(
        &BoundingBox::new(-0.029, 0.029, -0.058, -0.018),
        SideLength::Long(700),
    );
    write_figure(&viewport, &dir.join("rotor_pole.svg"), |cr| {
        cr.rotate(
            rotor.d_axis_offset() / f64::from(rotor.pole_pairs().get())
                + std::f64::consts::FRAC_PI_2,
        );
        rotor.drawable().draw(cr)?;
        for zone in rotor.winding_zones(&CoilLayout::Single) {
            zone.into_drawable().draw(cr)?;
        }
        for magnet in rotor.interior_magnets(true) {
            magnet.into_drawable().draw(cr)?;
        }
        Ok(())
    })
}

fn plot_flux_barrier(core: &RotCore, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use crate::machines::fls_364_v1::rotor_flux_barrier;
    use crate::materials::nmf_12j;
    use std::f64::consts::FRAC_PI_2;

    let mut contour = rotor_flux_barrier(nmf_12j())
        .combine(core.as_core_ref())?
        .into_iter()
        .next()
        .ok_or("rotor flux barrier has no cutouts")?;
    // Align the first pole with negative y so the V opens upwards in the SVG.
    let pole_axis = core.d_axis_offset() / f64::from(core.pole_pairs().get());
    contour.rotate([0.0, 0.0], pole_axis + FRAC_PI_2);
    let mut outline = SLOT_STYLE;
    outline.background_color.a = 0.0;
    outline.line_width = 1.0;
    let barrier = DrawableCow::new(contour, outline);
    let viewport = padded_viewport(barrier.bounding_box(), 600);
    write_figure(&viewport, &dir.join("rotor_flux_barrier.svg"), |cr| {
        barrier.draw(cr)
    })?;
    Ok(())
}

/// Dimension a detail of the slotless linear SPM motor.
pub fn plot_linear_air_gaps(
    motor: &LinMachine,
    dir: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let stator = motor.stator();
    let rotor = motor.rotor();
    let stator_sleeve = stator
        .sleeve()
        .ok_or("missing stator sleeve")?
        .thickness()
        .get::<millimeter>();
    let rotor_sleeve = rotor
        .sleeve()
        .ok_or("missing rotor sleeve")?
        .thickness()
        .get::<millimeter>();
    let clearance = motor.geometric_air_gap().get::<millimeter>();
    let gap = motor.core_air_gap().get::<millimeter>();
    // Each assembly spans its core, the surface layer and its sleeve.
    let winding = stator.bounding_box().height() * 1000.0
        - stator.core().height().get::<millimeter>()
        - stator_sleeve;
    let magnets = rotor.bounding_box().height() * 1000.0
        - rotor.core().height().get::<millimeter>()
        - rotor_sleeve;
    let viewport = Viewport::new([0.0, 0.0], 1.0, 850, 288);
    write_figure(&viewport, &dir.join("linear_spm_air_gaps.svg"), |cr| {
        // The stator surface is at y = 0, the rotor surface at y = -gap.
        let scale = 11.0;
        let bottom = 144.0 + gap * scale / 2.0;
        let top = bottom - gap * scale;
        // Show three complete pairs of coil sides and two magnet poles.
        let left = 150.0;
        let width = 44.0 * scale;
        let centre = left + width / 2.0;
        let right = left + width;
        cr.save()?;
        cr.rectangle(left, 4.0, width, 280.0);
        cr.clip();
        cr.translate(centre, bottom);
        cr.scale(scale * 1000.0, scale * 1000.0);
        cr.translate(-stator.core().width().get::<meter>() / 2.0, 0.0);
        draw_machine(motor, cr)?;
        cr.restore()?;

        cr.set_source_rgb(0.0, 0.0, 0.0);
        cr.set_font_size(19.0);
        label(cr, centre, top - 25.0, "Rotor core")?;
        label(cr, centre, bottom + 25.0, "Stator core")?;
        cr.set_line_width(1.0);
        for y in [top, bottom] {
            cr.move_to(113.0, y);
            cr.line_to(left, y);
            cr.stroke()?;
        }
        // Draw the dimension arrows at the same size as the other schematics.
        let dimension = |x: f64, start: f64, end: f64| {
            cr.save()?;
            cr.translate(x, (start + end) / 2.0);
            cr.scale(30.0, 30.0);
            cr.set_line_width(0.05);
            let half = (end - start) / 60.0;
            arrow(cr, [0.0, 0.0], [0.0, -half])?;
            arrow(cr, [0.0, 0.0], [0.0, half])?;
            cr.restore()
        };
        dimension(130.0, top, bottom)?;
        label(cr, 63.0, 130.0, "Core gap")?;
        label(cr, 63.0, 158.0, &format!("{gap:.0} mm"))?;

        // Chain the individual dimensions along the same interfaces as the core gap.
        let mut y = top;
        cr.set_font_size(17.0);
        cr.move_to(right, top);
        cr.line_to(right + 35.0, top);
        cr.stroke()?;
        for (name, thickness) in [
            ("Magnets", magnets),
            ("Rotor sleeve", rotor_sleeve),
            ("Clearance", clearance),
            ("Stator sleeve", stator_sleeve),
            ("Winding", winding),
        ] {
            let end = y + thickness * scale;
            cr.move_to(right, end);
            cr.line_to(right + 35.0, end);
            cr.stroke()?;
            dimension(right + 22.0, y, end)?;
            cr.move_to(right + 44.0, (y + end) / 2.0 + 6.0);
            cr.show_text(&format!("{name}: {thickness:.0} mm"))?;
            y = end;
        }
        Ok(())
    })?;
    Ok(())
}

fn draw_current_displacement(dir: &Path) -> Result<(), cairo_viewport::Error> {
    let viewport = Viewport::new([0.0, 0.0], 1.0, 720, 328);
    write_figure(&viewport, &dir.join("current_displacement.svg"), |cr| {
        cr.scale(40.0, 40.0);
        cr.translate(0.0, 1.25);
        cr.set_font_size(0.42);
        cr.set_line_width(0.04);

        // Show the bar ends beyond the stack for clarity in this schematic.
        let gray = stem_machine::stem_core::GRAY;
        for (top, name) in [(-0.95, "Stator core"), (5.0, "Rotor core")] {
            cr.rectangle(1.3, top, 8.4, 1.15);
            // Tint the core grey against the white background for legible labels.
            cr.set_source_rgba(gray.r.into(), gray.g.into(), gray.b.into(), 0.5);
            cr.fill_preserve()?;
            cr.set_source_rgb(0.0, 0.0, 0.0);
            cr.stroke()?;
            label(cr, 5.5, top + 0.575, name)?;
        }
        label(cr, 5.5, 0.6, "Air gap")?;
        cr.rectangle(0.5, 1.0, 10.0, 4.0);
        cr.set_source_rgb(1.0, 0.91, 0.80);
        cr.fill_preserve()?;
        cr.set_source_rgb(0.62, 0.33, 0.15);
        cr.stroke()?;

        // Clockwise circulation adds to the axial current at the opening.
        cr.set_source_rgb(0.73, 0.18, 0.10);
        cr.set_line_width(0.07);
        cr.move_to(1.8, 1.5);
        cr.line_to(9.2, 1.5);
        cr.curve_to(10.0, 1.5, 10.0, 4.5, 9.2, 4.5);
        cr.line_to(1.8, 4.5);
        cr.curve_to(1.0, 4.5, 1.0, 1.5, 1.8, 1.5);
        cr.stroke()?;
        arrow(cr, [5.0, 1.5], [5.65, 1.5])?;
        arrow(cr, [6.0, 4.5], [5.35, 4.5])?;
        label(cr, 5.5, 3.91, "Eddy current")?;
        cr.set_source_rgb(0.05, 0.35, 0.55);
        arrow(cr, [2.0, 3.0], [9.0, 3.0])?;
        label(cr, 5.5, 2.4, "Main current")?;

        // For fractional height t, sketch J = 0.5 + 4.5 t² in drawing units.
        // Its mean is 2, so the dashed reference encloses the same area.
        let profile = || {
            cr.move_to(12.5, 5.0);
            cr.curve_to(12.5, 5.0 - 4.0 / 3.0, 14.0, 1.0 + 4.0 / 3.0, 17.0, 1.0);
        };
        profile();
        cr.line_to(12.0, 1.0);
        cr.line_to(12.0, 5.0);
        cr.close_path();
        cr.set_source_rgb(0.88, 0.95, 0.93);
        cr.fill()?;
        cr.set_source_rgb(0.0, 0.42, 0.34);
        profile();
        cr.stroke()?;
        cr.set_source_rgb(0.05, 0.35, 0.55);
        cr.set_dash(&[0.18, 0.12], 0.0);
        cr.move_to(14.0, 5.0);
        cr.line_to(14.0, 1.0);
        cr.stroke()?;
        cr.set_dash(&[], 0.0);
        cr.set_source_rgb(0.08, 0.16, 0.24);
        cr.set_line_width(0.04);
        arrow(cr, [12.0, 5.0], [12.0, 0.4])?;
        arrow(cr, [12.0, 5.0], [17.6, 5.0])?;
        label(cr, 13.1, 0.5, "Height")?;
        label(cr, 14.8, 5.6, "Current density")?;
        Ok(())
    })
}

fn plot_custom_slot(dir: &Path) -> Result<(), cairo_viewport::Error> {
    // Work in drawing millimetres, with positive y pointing into the core.
    let viewport = Viewport::new([6.0, 1.5], 30.0, 360, 294);
    let slot = CustomRotorSlot;
    let points: Vec<_> = slot
        .outline()
        .points()
        .map(|[x, y]| [x * 1e3, y * 1e3])
        .collect();
    let profile = |cr: &cairo::Context| {
        cr.set_source_rgb(0.08, 0.16, 0.24);
        cr.set_line_width(0.065);
        cr.set_font_size(0.60);
        cr.move_to(points[0][0], points[0][1]);
        for &[x, y] in &points[1..] {
            cr.line_to(x, y);
        }
        cr.stroke()
    };

    write_figure(&viewport, &dir.join("custom_slot.svg"), |cr| {
        profile(cr)?;
        cr.set_line_width(0.04);
        cr.set_source_rgb(0.30, 0.40, 0.48);
        arrow(cr, [-5.4, 0.0], [5.0, 0.0])?;
        arrow(cr, [0.0, -1.1], [0.0, 7.65])?;
        label(cr, 5.35, 0.0, "x")?;
        label(cr, 0.4, 7.65, "y")?;

        for (i, &[x, y]) in points.iter().enumerate() {
            cr.set_source_rgb(0.74, 0.33, 0.12);
            cr.new_sub_path();
            cr.arc(x, y, 0.12, 0.0, std::f64::consts::TAU);
            cr.fill()?;
            let (dx, dy) = match i {
                0 | 7 => (0.0, -0.55),
                1 | 6 => (0.75, -0.22),
                _ => (0.50, 0.0),
            };
            label(cr, x + x.signum() * dx, y + dy, &(i + 1).to_string())?;
        }
        Ok(())
    })?;

    write_figure(&viewport, &dir.join("slot_leakage.svg"), |cr| {
        let top = slot.opening_height().get::<millimeter>();
        let bottom = slot.height().get::<millimeter>();
        let cut = (top + bottom) / 2.0;
        let half_width = slot
            .width_at(Length::new::<millimeter>(cut))
            .get::<millimeter>()
            / 2.0;

        // Clip both fills to the slot. The opening above `top` stays white.
        cr.save()?;
        for &[x, y] in &points {
            cr.line_to(x, y);
        }
        cr.clip();
        cr.set_source_rgb(0.92, 0.95, 0.96);
        cr.rectangle(-6.0, top, 12.0, cut - top);
        cr.fill()?;
        cr.set_source_rgb(1.0, 0.78, 0.50);
        cr.rectangle(-6.0, cut, 12.0, bottom - cut);
        cr.fill()?;
        cr.restore()?;

        profile(cr)?;
        cr.set_line_width(0.04);
        cr.move_to(-slot.opening_width().get::<millimeter>() / 2.0, top);
        cr.line_to(slot.opening_width().get::<millimeter>() / 2.0, top);
        cr.stroke()?;
        arrow(cr, [0.0, cut], [-half_width, cut])?;
        arrow(cr, [0.0, cut], [half_width, cut])?;
        label(cr, 0.0, cut - 0.55, "s(u)")?;
        label(cr, 0.0, (bottom + cut) / 2.0, "A(u)")?;
        cr.set_dash(&[0.14, 0.12], 0.0);
        for (x, y) in [(half_width, cut), (points[4][0], bottom)] {
            cr.move_to(x, y);
            cr.line_to(5.0, y);
        }
        cr.stroke()?;
        cr.set_dash(&[], 0.0);
        arrow(cr, [4.7, bottom], [4.7, cut])?;
        label(cr, 5.15, (bottom + cut) / 2.0, "u")
    })
}

fn label(cr: &cairo::Context, x: f64, y: f64, text: &str) -> Result<(), cairo::Error> {
    let size = cr.text_extents(text)?;
    cr.move_to(
        x - size.x_bearing() - size.width() / 2.0,
        y - size.y_bearing() - size.height() / 2.0,
    );
    cr.show_text(text)
}

fn arrow(cr: &cairo::Context, [x, y]: [f64; 2], [a, b]: [f64; 2]) -> Result<(), cairo::Error> {
    // Fill one outline so the stem ends at the base of the triangular head.
    let length = (a - x).hypot(b - y);
    let half_width = cr.line_width() / 2.0;
    cr.save()?;
    cr.translate(a, b);
    cr.rotate((b - y).atan2(a - x));
    cr.move_to(0.0, 0.0);
    cr.line_to(-0.28, 0.12);
    cr.line_to(-0.28, half_width);
    cr.line_to(-length, half_width);
    cr.line_to(-length, -half_width);
    cr.line_to(-0.28, -half_width);
    cr.line_to(-0.28, -0.12);
    cr.fill()?;
    cr.restore()
}

fn winding_zones() -> (ZoneDrawablesConfig, ZoneDrawablesConfig) {
    let stator_zones = ZoneDrawablesConfig::new(
        ZoneBackgroundColor::Phase,
        ZoneCenterConfig::Arrow(ZoneArrowConfig::new(false, 0.8, None)),
        true,
    );
    let rotor_zones =
        ZoneDrawablesConfig::new(ZoneBackgroundColor::Default, ZoneCenterConfig::None, true);
    (stator_zones, rotor_zones)
}

fn padded_viewport(bounds: BoundingBox, pixels: u32) -> Viewport {
    let margin = 0.05 * bounds.width().max(bounds.height());
    let bounds = BoundingBox::new(
        bounds.xmin() - margin,
        bounds.xmax() + margin,
        bounds.ymin() - margin,
        bounds.ymax() + margin,
    );
    Viewport::from_bounding_box(&bounds, SideLength::Long(pixels))
}

fn write_figure(
    viewport: &Viewport,
    path: &Path,
    draw: impl FnOnce(&cairo::Context) -> Result<(), cairo::Error>,
) -> Result<(), cairo_viewport::Error> {
    viewport.write_to_file(path, |cr| {
        cr.set_source_rgb(1.0, 1.0, 1.0);
        cr.paint()?;
        draw(cr)
    })
}
