use std::path::PathBuf;

use book_examples::{fls_364_v1, visualization};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let (Some(dir), None) = (args.next(), args.next()) else {
        return Err("usage: plot <output-directory>".into());
    };
    let motor = fls_364_v1::build()?;
    let dir = PathBuf::from(dir);
    visualization::plot_book_figures(&motor, &dir)?;
    visualization::plot_meas_servo(&dir)
}
