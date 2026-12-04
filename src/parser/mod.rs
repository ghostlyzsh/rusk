use crate::lexer::{Token, TokenKind};
use crate::lexer::TokenKind::*;
use crate::parser::ast::{Expr, ExprKind, LitKind};
use anyhow::{Error, Result};
use crate::parser::error::{ErrorKind, ParseError};
use crate::parser::error::ErrorKind::*;
use crate::span::{SourceFile, Span};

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
            self.current_pos += token.span.len();
            if token.kind == Whitespace {
                while let Some(Token { kind, span }) = self.first() {
                    if kind != Whitespace { break }
                    self.tokenizer.next();
                    self.current_pos += span.len();
                }
                let token = self.tokenizer.next();
                if let Some(ref token) = token {
                    self.current_pos += token.span.len();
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
            return Err(self.error(ExpectedNewline, expr.span, "Expected newline after expression"));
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
                    span: Span::new(lhs.span.start, rhs.span.end),
                    kind: ExprKind::Add(Box::new(lhs), Box::new(rhs)),
                },
                Minus => Expr {
                    span: Span::new(lhs.span.start, rhs.span.end),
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
                    span: Span::new(lhs.span.start, rhs.span.end),
                    kind: ExprKind::Mul(Box::new(lhs), Box::new(rhs)),
                });
            }
            Some(Token { kind: Slash, .. }) => {
                self.next();
                let rhs = self.factor()?;
                return Ok(Expr {
                    span: Span::new(lhs.span.start, rhs.span.end),
                    kind: ExprKind::Div(Box::new(lhs), Box::new(rhs)),
                });
            }
            _ => {}
        }

        Ok(lhs)
    }
    pub fn literal(&mut self) -> Result<Expr> {
        let Some(next) = self.next() else {
            return Err(self.error(EarlyEof, Span::at(self.current_pos), "Unexpected end of input"));
        };
        match next.kind {
            Number(n) => {
                Ok(Expr {
                    kind: ExprKind::Literal(LitKind::Number(n)),
                    span: next.span,
                })
            }
            Text(str, did_close) => {
                if !did_close {
                    return Err(self.error(UnclosedString, next.span, "Unclosed string literal"));
                }
                Ok(Expr {
                    kind: ExprKind::Literal(LitKind::Text(str)),
                    span: next.span,
                })
            }
            OpenParen => {
                let expr = self.expr()?;
                match self.next() {
                    Some(Token { kind: CloseParen, span: close_paren_span }) => Ok(Expr {
                        kind: ExprKind::Group(Box::new(expr)),
                        span: Span::new(next.span.start, close_paren_span.end),
                    }),
                    _ => Err(self.error(UnexpectedToken, next.span, "Expected closing parenthesis \')\'")),
                }
            }
            Newline => Err(self.error(UnexpectedEndOfLine, next.span, "Unexpected end of line")),
            Unknown => Err(self.error(UnknownToken, next.span,
                          format!("Unknown character \'{}\'", next.span.get_slice(&self.source_file).unwrap()))),
            token_kind => {
                if token_kind == Eof {
                    Err(self.error_no_msg(EarlyEof, Span::zero()))
                } else {
                    Err(self.error(UnexpectedToken, next.span,
                        format!("Unexpected token \'{}\'", next.span.get_slice(&self.source_file).unwrap())))
                }
            },
        }
    }

    fn error(&mut self, kind: ErrorKind, span: Span, message: impl ToString) -> Error {
        ParseError::new(kind, span, message).into()
    }
    fn error_no_msg(&mut self, kind: ErrorKind, span: Span) -> Error {
        ParseError::new_no_msg(kind, span).into()
    }
}