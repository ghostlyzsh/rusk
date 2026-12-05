use std::borrow::Cow;
use std::fmt::Display;
use crate::span::Span;

const RED: &str = "\x1b[1;91m";
const BLUE: &str = "\x1b[1;94m";
const RESET: &str = "\x1b[0m";

#[derive(Debug, Clone)]
pub struct ParseError<'a> {
    pub kind: ErrorKind,
    pub span: Span,
    pub line_number: Option<usize>,
    pub col_number: Option<usize>,
    pub line: Option<Cow<'a, str>>,
    pub message: Option<String>,
}
impl<'a> ParseError<'a> {
    pub fn new(kind: ErrorKind, span: Span, message: impl ToString) -> Self {
        Self {
            kind,
            span,
            line_number: None,
            col_number: None,
            line: None,
            message: Some(message.to_string()),
        }
    }
    pub fn new_no_msg(kind: ErrorKind, span: Span) -> Self {
        Self {
            kind,
            span,
            line_number: None,
            col_number: None,
            line: None,
            message: None,
        }
    }
}

impl<'a> Display for ParseError<'a> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let (Some(line_number), Some(col_number), Some(line), Some(message))
            = (&self.line_number, &self.col_number, &self.line, &self.message) {
            fmt.write_fmt(format_args!("\
{RED}error{RESET}: {message} at {line_number}:{col_number}
{BLUE}{line_number} |{RESET} {line}
{BLUE}{} |{RESET} {RED}{}{}{RESET}", " ".repeat(line_number.to_string().len()),
                " ".repeat(*col_number-1), "^".repeat(self.span.len())))
        } else if let Some(message) = &self.message {
            fmt.write_fmt(format_args!("\
{RED}error{RESET}: {message} at {}", self.span.start))
        } else {
            fmt.write_fmt(format_args!("\
{RED}error{RESET}: {:?} at {}", self.kind, self.span.start))
        }
    }
}
impl<'a> std::error::Error for ParseError<'a> {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Confused,
    EarlyEof,
    UnknownToken,
    UnexpectedToken,
    UnexpectedEndOfLine,
    ExpectedNewline,
    UnclosedString,
    IndentationError,
}