use std::path::PathBuf;

use my_machines::machines::{asm112, fls_364_v1, linear_spm};
use my_machines::visualization;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let (Some(dir), None) = (args.next(), args.next()) else {
        return Err("usage: plot <output-directory>".into());
    };
    let dir = PathBuf::from(dir);
    visualization::plot_fls_364_v1(&fls_364_v1::build()?, &dir)?;
    let linear = linear_spm::build()?;
    visualization::plot_machine(&linear, &dir.join("linear_spm.svg"))?;
    visualization::plot_meas_servo(&dir)?;
    let asynchronous = asm112::build()?;
    visualization::plot_machine(&asynchronous, &dir.join("asm112.svg"))?;
    if dir.join("sweep.csv").is_file() {
        visualization::plot_slot_sweep(&dir)?;
    }
    Ok(())
}
