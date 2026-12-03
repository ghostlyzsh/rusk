use std::fmt::Display;

#[derive(Debug)]
pub struct ParseError {
    pub kind: ErrorKind,
    pub position: u32,
    pub character: Option<char>,
}
impl ParseError {
    pub fn new(kind: ErrorKind, position: u32, character: Option<char>) -> Self {
        Self {
            kind,
            position,
            character,
        }
    }
}

impl Display for ParseError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fmt.write_fmt(format_args!("ParseError: {:?} {:?} at {}", self.kind, self.character, self.position))
    }
}
impl std::error::Error for ParseError {}

#[derive(Debug)]
pub enum ErrorKind {
    EarlyEof,
    UnknownToken,
    UnexpectedToken,
}