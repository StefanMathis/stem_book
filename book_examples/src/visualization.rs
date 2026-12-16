use std::{fs, path::Path};

use cairo_viewport::{BoundingBox, SideLength, Viewport, bounding_box::ToBoundingBox, cairo};
use stem_machine::prelude::*;
use stem_machine::stem_slot::SLOT_STYLE;

use crate::custom_slot::CustomRotorSlot;

/// Generate the FLS-364 V1 figures used in the book.
pub fn plot_book_figures(motor: &RotMachine, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(dir)?;
    // Keep the core and assembly figures at the same scale as the full motor.
    let viewport = padded_viewport(motor.bounding_box(), 800);
    let (stator_zones, rotor_zones) = winding_zones();

    write_figure(&viewport, &dir.join("fls_364_v1.svg"), |cr| {
        let stator = motor.stator().drawables(&stator_zones, true);
        let rotor = motor.rotor().drawables(&rotor_zones, true);
        for drawable in stator.chain(rotor) {
            drawable.draw(cr)?;
        }
        Ok(())
    })?;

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
    cr.move_to(x, y);
    cr.line_to(a, b);
    cr.stroke()?;
    cr.save()?;
    cr.translate(a, b);
    cr.rotate((b - y).atan2(a - x));
    cr.move_to(0.0, 0.0);
    cr.line_to(-0.28, 0.12);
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
