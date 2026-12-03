use crate::lexer::Token;
use crate::lexer::TokenKind::*;
use crate::parser::ast::{Expr, ExprKind, LitKind};
use anyhow::{Error, Result};
use crate::parser::error::{ErrorKind, ParseError};
use crate::parser::error::ErrorKind::*;

pub mod ast;
pub mod error;

pub struct Parser<T: Iterator<Item = Token>> {
    tokenizer: T,
    current_pos: u32,
    line: u32,
    source: String,
}
impl<T: Iterator<Item = Token> + Clone> Parser<T> {
    pub fn new(tokenizer: T, source: impl ToString) -> Self {
        Self {
            tokenizer,
            current_pos: 0,
            line: 0,
            source: source.to_string(),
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
                return self.tokenizer.next();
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
            return Err(self.error(EarlyEof));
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
                    _ => Err(self.error(UnexpectedToken)),
                }
            }
            Unknown => Err(self.error(UnknownToken)),
            _ => {
                println!("{:?}", next);
                Err(self.error(UnexpectedToken))
            },
        }
    }

    fn error(&mut self, kind: ErrorKind) -> Error {
        ParseError::new(kind, self.current_pos, self.source.chars().nth(self.current_pos as usize)).into()
    }
}