pub mod lexer;
pub mod parser;
pub mod span;
pub mod codegen;

use anyhow::Result;
use clap::Parser as ClapParser;
use llvm_sys::core::LLVMDumpModule;
use crate::codegen::{start_codegen, CodegenContext};
use crate::lexer::tokenize;
use crate::parser::error::ParseError;
use crate::parser::Parser;
use crate::span::SourceFile;

#[derive(ClapParser)]
struct Options {
    input: String,
}

fn main() -> Result<()> {
    let options = Options::parse();

    let contents = std::fs::read_to_string(options.input.clone())?;

    // let tokens = tokenize(&contents, 0).collect::<Vec<_>>();
    // println!("{:?}", tokens);

    let source_file = SourceFile::new(contents.clone());
    let mut parser = Parser::new(tokenize(&contents, 0), source_file.clone());
    let mut exprs_result = Vec::new();
    loop {
        let expr = parser.expr_statement();
        exprs_result.push(expr);
        if parser.is_eof() {
            break;
        }
    }
    let mut did_error = false;
    let exprs = exprs_result.iter().filter_map(|expr| {
        match expr {
            Ok(expr) => Some(expr),
            Err(e) => {
                if let Some(error) = e.downcast_ref::<ParseError>() {
                    let mut error = error.clone();
                    let (line_number, line_start) = source_file.get_line_number_pos(error.span.start);
                    error.line_number = Some(line_number + 1);
                    error.col_number = Some(error.span.start - line_start + 1);
                    error.line = source_file.get_line(line_number);
                    eprintln!("{}", error);
                } else {
                    eprintln!("{}", e);
                }
                did_error = true;
                None
            }
        }
    }).collect::<Vec<_>>();
    // don't do codegen with incomplete expressions
    if did_error {
        return Ok(());
    }
    println!("{:#?}", exprs);

    let mut codegen_context = CodegenContext::new(source_file);

    unsafe {
        start_codegen(&mut codegen_context, exprs.clone())?;
        LLVMDumpModule(codegen_context.module);
    }


    Ok(())
}
