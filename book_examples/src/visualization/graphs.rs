//! Quantitative plots for the material, winding and slot experiments.

use std::{error::Error, num::NonZeroU16, ops::Range, path::Path};

use plotters::{
    element::DashedPathElement,
    prelude::{Color, *},
    style::full_palette::GREEN_800,
};
use stem_machine::prelude::*;

use crate::materials::{B_TESLA, H_A_PER_M, IRON_FILL_FACTOR};

/// Plot the CSV produced by the reader's Python script, without rerunning the model.
pub fn plot_slot_sweep(dir: &Path) -> Result<(), Box<dyn Error>> {
    let csv = std::fs::read_to_string(dir.join("sweep.csv"))?;
    let mut rows = Vec::new();
    for line in csv.lines().skip(1) {
        let values = line
            .split(',')
            .map(str::parse::<f64>)
            .collect::<Result<Vec<_>, _>>()?;
        let row: [f64; 4] = values
            .try_into()
            .map_err(|_| "expected four sweep columns")?;
        rows.push(row);
    }
    super::plot_slot_profiles(dir, &rows)?;

    let path = dir.join("slot_sweep.svg");
    let root = SVGBackend::new(&path, (960, 380)).into_drawing_area();
    root.fill(&WHITE)?;
    let panels = root.split_evenly((1, 2));
    for (panel, label, range, columns) in [
        (
            &panels[0],
            "Bar resistance correction factor at 50 Hz",
            1.0..1.23,
            &[(3, "50 Hz", GREEN_800)][..],
        ),
        (
            &panels[1],
            "Cage phase resistance (µΩ)",
            95.0..180.0,
            &[(1, "DC", BLUE), (2, "50 Hz", RED)][..],
        ),
    ] {
        let mut chart = ChartBuilder::on(panel)
            .margin(16)
            .x_label_area_size(48)
            .y_label_area_size(76)
            .build_cartesian_2d(7.5..22.75, range)?;
        chart
            .configure_mesh()
            .x_desc("Rotor slot height (mm)")
            .y_desc(label)
            .x_labels(8)
            .x_label_formatter(&|x| format!("{x:.0}"))
            .y_labels(6)
            .max_light_lines(1)
            .label_style(("sans-serif", 17))
            .axis_desc_style(("sans-serif", 19))
            .draw()?;
        for &(column, name, colour) in columns {
            let points = rows.iter().map(|row| (row[0], row[column]));
            chart
                .draw_series(LineSeries::new(points.clone(), colour.stroke_width(2)))?
                .label(name)
                .legend(move |(x, y)| {
                    PathElement::new([(x, y), (x + 20, y)], colour.stroke_width(2))
                });
            chart.draw_series(points.map(|p| Circle::new(p, 4, colour.filled())))?;
        }
        if columns.len() > 1 {
            chart
                .configure_series_labels()
                .position(SeriesLabelPosition::UpperRight)
                .background_style(WHITE)
                .border_style(BLACK)
                .label_font(("sans-serif", 17))
                .draw()?;
        }
    }
    root.present()?;
    Ok(())
}

pub(super) fn steel(steel: &Material, dir: &Path) -> Result<(), Box<dyn Error>> {
    let path = dir.join("steel_magnetization.svg");
    let root = SVGBackend::new(&path, (480, 340)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root)
        .margin(16)
        .x_label_area_size(48)
        .y_label_area_size(74)
        .build_cartesian_2d(0.0..1600.0, 0.0..1.6)?;
    chart
        .configure_mesh()
        .x_desc("Field strength H (A/m)")
        .y_desc("Sheet flux density B (T)")
        .x_labels(6)
        .label_style(("sans-serif", 17))
        .axis_desc_style(("sans-serif", 19))
        .draw()?;
    let points = H_A_PER_M
        .into_iter()
        .zip(B_TESLA)
        .take_while(|(h, _)| *h <= 1600.0);
    chart.draw_series(LineSeries::new(points.clone(), GREEN_800.stroke_width(2)))?;
    chart.draw_series(points.map(|p| Circle::new(p, 4, BLUE.filled())))?;
    root.present()?;

    let path = dir.join("steel_permeability.svg");
    let root = SVGBackend::new(&path, (480, 340)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root)
        .margin(16)
        .x_label_area_size(48)
        .y_label_area_size(74)
        .build_cartesian_2d(0.0..2.0, 0.0..10000.0)?;
    chart
        .configure_mesh()
        .x_desc("Stack flux density B (T)")
        .y_desc("Relative permeability")
        .x_labels(6)
        .label_style(("sans-serif", 17))
        .axis_desc_style(("sans-serif", 19))
        .draw()?;
    let permeability = steel.relative_permeability();
    let curve = (0..=200).map(|i| {
        let b = MagneticFluxDensity::new::<tesla>(f64::from(i) / 100.0);
        (b.get::<tesla>(), permeability.eval(&[b.into()]))
    });
    chart
        .draw_series(LineSeries::new(curve, GREEN_800.stroke_width(2)))?
        .label("Model")
        .legend(|(x, y)| PathElement::new([(x, y), (x + 20, y)], GREEN_800.stroke_width(2)));
    // Compare with the stack data before the low-field approximation.
    let measured = H_A_PER_M
        .into_iter()
        .zip(B_TESLA)
        .filter_map(|(h, b_sheet)| {
            if h == 0.0 {
                return None; // B / (μ₀ H) is undefined at the origin.
            }
            let b_air = VACUUM_PERMEABILITY_UNITLESS * h;
            let b_stack = IRON_FILL_FACTOR * b_sheet + (1.0 - IRON_FILL_FACTOR) * b_air;
            (b_stack <= 2.0).then(|| Circle::new((b_stack, b_stack / b_air), 4, BLUE.filled()))
        });
    chart
        .draw_series(measured)?
        .label("Stack data")
        .legend(|(x, y)| Circle::new((x + 10, y), 4, BLUE.filled()));
    chart
        .configure_series_labels()
        .position(SeriesLabelPosition::UpperRight)
        .background_style(WHITE)
        .border_style(BLACK)
        .label_font(("sans-serif", 17))
        .draw()?;
    root.present()?;
    Ok(())
}

pub(super) fn stator_harmonics(
    stator: &DistributedWinding,
    alternative: &DistributedWinding,
    dir: &Path,
) -> Result<(), Box<dyn Error>> {
    let path = dir.join("stator_harmonics.svg");
    let root = SVGBackend::new(&path, (900, 540)).into_drawing_area();
    root.fill(&WHITE)?;
    let phase = NonZeroU16::MIN;
    for (panel, winding) in root.split_evenly((2, 1)).iter().zip([stator, alternative]) {
        // Omit the 100% working wave so both panels can share a 0–25% scale.
        let mut chart = ChartBuilder::on(panel)
            .caption(format!("{} slots", winding.slots()), ("sans-serif", 21))
            .margin(10)
            .x_label_area_size(45)
            .y_label_area_size(70)
            .build_cartesian_2d(0.0..41.0, 0.0..25.0)?;
        chart
            .configure_mesh()
            .x_desc("Mechanical spatial order (working wave omitted)")
            .y_desc("Relative MMF (%)")
            .x_labels(9)
            .x_label_formatter(&|x| format!("{x:.0}"))
            .y_labels(6)
            .label_style(("sans-serif", 17))
            .axis_desc_style(("sans-serif", 19))
            .draw()?;
        let working = winding.relative_mmf_amplitude(phase, SpatialOrder::Electrical(1));
        let bars = (1..=40).filter_map(|nu| {
            if nu == u32::from(winding.pole_pairs().get()) {
                return None;
            }
            let amplitude = winding.relative_mmf_amplitude(phase, SpatialOrder::Mechanical(nu));
            let x = f64::from(nu);
            let color = if nu == 1 { RED } else { BLUE };
            Some(Rectangle::new(
                [(x - 0.3, 0.0), (x + 0.3, 100.0 * amplitude / working)],
                color.filled(),
            ))
        });
        chart.draw_series(bars)?;
    }
    root.present()?;
    Ok(())
}

pub(super) fn current_displacement(motor: &RotMachine, dir: &Path) -> Result<(), Box<dyn Error>> {
    let rotor = motor.rotor();
    let cage = rotor.winding().ok_or("FLS-364 V1 has no rotor winding")?;
    let core = rotor.core().as_core_ref();
    let phase = NonZeroU16::MIN;
    let resistance = cage.resistance(core, phase);
    // Use the same rounded effective air gap as the tutorial.
    let effective_air_gap = Length::new::<millimeter>(0.683);
    let inductance = cage.slot_leakage_inductance(core, phase, effective_air_gap);
    frequency_plot(
        &dir.join("rotor_resistance.svg"),
        "Cage phase resistance (µΩ)",
        80.0..240.0,
        SeriesLabelPosition::UpperLeft,
        |inputs| resistance.eval(inputs).get::<microohm>(),
    )?;
    frequency_plot(
        &dir.join("rotor_slot_leakage.svg"),
        "Slot leakage inductance (nH)",
        175.0..195.0,
        SeriesLabelPosition::LowerLeft,
        |inputs| inductance.eval(inputs).get::<nanohenry>(),
    )
}

fn frequency_plot(
    path: &Path,
    quantity: &str,
    range: Range<f64>,
    legend: SeriesLabelPosition,
    value: impl Fn(&[DynQuantity<f64>]) -> f64,
) -> Result<(), Box<dyn Error>> {
    let root = SVGBackend::new(path, (480, 340)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root)
        .margin(16)
        .x_label_area_size(48)
        .y_label_area_size(74)
        .build_cartesian_2d(0..500, range)?;
    chart
        .configure_mesh()
        .x_desc("Rotor current frequency (Hz)")
        .y_desc(quantity)
        .x_labels(6)
        .y_labels(6)
        .label_style(("sans-serif", 17))
        .axis_desc_style(("sans-serif", 19))
        .draw()?;
    let curve = |temp| {
        let value = &value;
        let temperature = ThermodynamicTemperature::new::<degree_celsius>(temp);
        (0..=500).step_by(5).map(move |hz| {
            let frequency = Frequency::new::<hertz>(f64::from(hz));
            (hz, value(&[temperature.into(), frequency.into()]))
        })
    };
    chart
        .draw_series(LineSeries::new(curve(20.0), BLUE.stroke_width(2)))?
        .label("20 °C")
        .legend(|(x, y)| PathElement::new([(x, y), (x + 20, y)], BLUE.stroke_width(2)));
    chart
        .draw_series(DashedLineSeries::new(
            curve(120.0),
            8,
            4,
            RED.stroke_width(2),
        ))?
        .label("120 °C")
        .legend(|(x, y)| DashedPathElement::new([(x, y), (x + 20, y)], 8, 4, RED.stroke_width(2)));
    chart
        .configure_series_labels()
        .position(legend)
        .background_style(WHITE)
        .border_style(BLACK)
        .label_font(("sans-serif", 17))
        .draw()?;
    root.present()?;
    Ok(())
}
