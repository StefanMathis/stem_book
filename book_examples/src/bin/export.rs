use my_machines::machines::fls_364_v1;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let motor = fls_364_v1::build()?;
    let yaml = serde_yaml::to_string(&motor)?;
    print!("{yaml}");
    Ok(())
}
