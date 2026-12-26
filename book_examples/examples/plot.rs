use std::path::PathBuf;

use book_examples::machines::{fls_364_v1, linear_spm};
use book_examples::{persistence, visualization};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let (Some(dir), None) = (args.next(), args.next()) else {
        return Err("usage: plot <output-directory>".into());
    };
    let dir = PathBuf::from(dir);
    visualization::plot_fls_364_v1(&fls_364_v1::build()?, &dir)?;
    let linear = linear_spm::build(&mut persistence::database()?)?;
    visualization::plot_machine(&linear, &dir.join("linear_spm.svg"))?;
    visualization::plot_linear_air_gaps(&linear, &dir)?;
    visualization::plot_meas_servo(&dir)
}
