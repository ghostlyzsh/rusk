pub mod lexer;

use anyhow::Result;
use clap::Parser as ClapParser;
use crate::lexer::tokenize;

#[derive(ClapParser)]
struct Options {
    input: String,
}

fn main() -> Result<()> {
    let options = Options::parse();

    let contents = std::fs::read_to_string(options.input.clone())?;

    let tokens = tokenize(&contents).collect::<Vec<_>>();

    println!("{:?}", tokens);

    Ok(())
}
