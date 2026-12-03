use crate::lexer::{Token, TokenKind};
use crate::lexer::TokenKind::*;
use crate::parser::ast::{Expr, ExprKind, LitKind};
use anyhow::{Error, Result};
use crate::parser::error::{ErrorKind, ParseError};
use crate::parser::error::ErrorKind::*;
use crate::span::SourceFile;

pub mod ast;
pub mod error;

pub struct Parser<T: Iterator<Item = Token>> {
    tokenizer: T,
    current_pos: usize,
    line: usize,
    source_file: SourceFile,
}
impl<T: Iterator<Item = Token> + Clone> Parser<T> {
    pub fn new(tokenizer: T, source_file: SourceFile) -> Self {
        Self {
            tokenizer,
            current_pos: 0,
            line: 0,
            source_file,
        }
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokenizer.next();
        if let Some(ref token) = token {
            self.current_pos += token.len;
            if token.kind == Whitespace {
                while let Some(Token { kind, len }) = self.first() {
                    if kind != Whitespace { break }
                    self.tokenizer.next();
                    self.current_pos += len;
                }
                let token = self.tokenizer.next();
                if let Some(ref token) = token {
                    self.current_pos += token.len;
                }
                return token;
            }
            if token.kind == Newline {
                self.line += 1;
            }
        }
        token
    }
    fn first(&mut self) -> Option<Token> {
        self.tokenizer.clone().find(|tok| tok.kind != Whitespace)
    }
    pub fn is_eof(&self) -> bool {
        self.tokenizer.clone().next().is_none()
    }
    fn eat_until(&mut self, kind: TokenKind) {
        while let Some(next) = self.next() && next.kind != kind {}
    }

    pub fn expr_statement(&mut self) -> Result<Expr> {
        let expr = match self.expr() {
            Ok(expr) => expr,
            Err(e) => {
                // error recovery
                self.eat_until(Newline);
                return Err(e);
            }
        };
        let peek = self.first();
        if let Some(token) = &peek && token.kind == Newline {
            self.next();
        } else if peek.is_none() {} else {
            return Err(self.error(ExpectedNewline, 0, "Expected newline after expression"));
        }
        Ok(expr)
    }
    pub fn expr(&mut self) -> Result<Expr> {

        self.term()
    }
    pub fn term(&mut self) -> Result<Expr> {
        let mut lhs = self.factor()?;
        while let Some(Token { kind, .. }) = self.first() && (kind == Plus || kind == Minus) {
            let op = self.next().unwrap();
            let rhs = self.factor()?;
            lhs = match op.kind {
                Plus => Expr {
                    kind: ExprKind::Add(Box::new(lhs), Box::new(rhs)),
                },
                Minus => Expr {
                    kind: ExprKind::Sub(Box::new(lhs), Box::new(rhs)),
                },
                _ => unreachable!(),
            };
        }

        Ok(lhs)
    }
    pub fn factor(&mut self) -> Result<Expr> {
        let lhs = self.literal()?;
        match self.first() {
            Some(Token { kind: Star, .. }) => {
                self.next();
                let rhs = self.factor()?;
                return Ok(Expr {
                    kind: ExprKind::Mul(Box::new(lhs), Box::new(rhs)),
                });
            }
            Some(Token { kind: Slash, .. }) => {
                self.next();
                let rhs = self.factor()?;
                return Ok(Expr {
                    kind: ExprKind::Div(Box::new(lhs), Box::new(rhs)),
                });
            }
            _ => {}
        }

        Ok(lhs)
    }
    pub fn literal(&mut self) -> Result<Expr> {
        let Some(next) = self.next() else {
            return Err(self.error(EarlyEof, 0, "Unexpected end of input"));
        };
        match next.kind {
            Number(n) => {
                Ok(Expr {
                    kind: ExprKind::Literal(LitKind::Number(n)),
                })
            }
            OpenParen => {
                let expr = self.expr()?;
                match self.next() {
                    Some(Token { kind: CloseParen, .. }) => Ok(Expr {
                        kind: ExprKind::Group(Box::new(expr)),
                    }),
                    _ => Err(self.error(UnexpectedToken, next.len, "Expected closing parenthesis \')\'")),
                }
            }
            Newline => Err(self.error(UnexpectedEndOfLine, 0, "Unexpected end of line")),
            Unknown => Err(self.error(UnknownToken, next.len,
                          format!("Unknown character \'{}\'", self.source_file.get_char(self.current_pos - next.len).unwrap()))),
            token_kind => {
                if token_kind == Eof {
                    Err(self.error_no_msg(EarlyEof, 0))
                } else {
                    Err(self.error(UnexpectedToken, next.len,
                        format!("Unexpected token \'{}\'", self.source_file.get_slice(self.current_pos - next.len, next.len).unwrap())))
                }
            },
        }
    }

    fn error(&mut self, kind: ErrorKind, len: usize, message: impl ToString) -> Error {
        ParseError::new(kind, self.current_pos - len, len, message).into()
    }
    fn error_no_msg(&mut self, kind: ErrorKind, len: usize) -> Error {
        ParseError::new_no_msg(kind, self.current_pos - len, len).into()
    }
}