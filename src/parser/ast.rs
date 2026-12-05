use std::ops::{Deref, DerefMut};
use crate::span::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Variable(String),
    Literal(LitKind),
    
    Set(Box<Expr>, Box<Expr>),
    If(Box<Expr>, Block),
    
    BinOp(BinOpKind, Box<Expr>, Box<Expr>),
    Group(Box<Expr>),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub exprs: Vec<Expr>,
    pub span: Span,
}
impl Deref for Block {
    type Target = Vec<Expr>;
    fn deref(&self) -> &Self::Target {
        &self.exprs
    }
}
impl DerefMut for Block {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.exprs
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LitKind {
    Number(f64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOpKind {
    Add,
    Sub,
    Mul,
    Div,
}