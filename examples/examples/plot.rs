use std::path::PathBuf;

use stem_book_examples::{fls_364_v1, visualization};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let motor = fls_364_v1::build()?;
    match args.next() {
        Some(flag) if flag == "--book-figures" => {
            let dir = args
                .next()
                .ok_or("expected a directory after --book-figures")?;
            visualization::plot_book_figures(&motor, &PathBuf::from(dir))
        }
        Some(path) => visualization::plot(&motor, &PathBuf::from(path)),
        None => visualization::plot(&motor, &PathBuf::from("fls_364_v1.svg")),
    }
}
