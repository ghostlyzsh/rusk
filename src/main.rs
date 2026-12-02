use anyhow::Result;
use clap::Parser as ClapParser;

#[derive(ClapParser)]
struct Options {
    input: String,
}

fn main() -> Result<()> {
    let options = Options::parse();

    let contents = std::fs::read_to_string(options.input.clone())?;

    Ok(())
}
