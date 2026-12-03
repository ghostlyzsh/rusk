pub mod lexer;
pub mod parser;

use anyhow::Result;
use clap::Parser as ClapParser;
use crate::lexer::tokenize;
use crate::parser::Parser;

#[derive(ClapParser)]
struct Options {
    input: String,
}

fn main() -> Result<()> {
    let options = Options::parse();

    let contents = std::fs::read_to_string(options.input.clone())?;

    let tokens = tokenize(&contents).collect::<Vec<_>>();

    println!("{:?}", tokens);
    let mut parser = Parser::new(tokenize(&contents), &contents);
    let expr = parser.expr();

    println!("{:?}", expr);

    Ok(())
}
