use std::{fs, path::Path};

use cairo_viewport::{BoundingBox, SideLength, Viewport, bounding_box::ToBoundingBox, cairo};
use stem_machine::prelude::*;
use stem_machine::stem_slot::SLOT_STYLE;

use crate::fls_364_v1::slots::{rotor_slot, stator_slot};

// ANCHOR: plot
pub fn plot(motor: &RotMachine, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let viewport = padded_viewport(motor.bounding_box(), 800);
    let (stator_zones, rotor_zones) = winding_zones();
    write_figure(&viewport, path, |cr| {
        for drawable in motor.stator().drawables(&stator_zones, true) {
            drawable.draw(cr)?;
        }
        for drawable in motor.rotor().drawables(&rotor_zones, true) {
            drawable.draw(cr)?;
        }
        Ok(())
    })?;
    Ok(())
}
// ANCHOR_END: plot

/// Generate the FLS-364 V1 figures used in the book.
pub fn plot_book_figures(motor: &RotMachine, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(dir)?;
    plot(motor, &dir.join("fls_364_v1.svg"))?;

    let stator_slot = DrawableCow::new(
        Contour::from(stator_slot().outline().into_owned()),
        SLOT_STYLE,
    );
    let rotor_slot = DrawableCow::new(
        Contour::from(rotor_slot().outline().into_owned()),
        SLOT_STYLE,
    );
    let slot_bounds = stator_slot.bounding_box().union(&rotor_slot.bounding_box());
    let slot_viewport = padded_viewport(slot_bounds, 400);
    write_figure(&slot_viewport, &dir.join("stator_slot.svg"), |cr| {
        stator_slot.draw(cr)
    })?;
    write_figure(&slot_viewport, &dir.join("rotor_slot.svg"), |cr| {
        rotor_slot.draw(cr)
    })?;

    // Keep the core and assembly figures at the same scale as the full motor.
    let viewport = padded_viewport(motor.bounding_box(), 800);
    let (stator_zones, rotor_zones) = winding_zones();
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
