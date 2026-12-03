use std::str::Chars;
use TokenKind::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub len: u32,
}
impl Token {
    pub fn new(kind: TokenKind, len: u32) -> Self {
        Self { kind, len }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Newline,
    Whitespace,
    Indent(u32), // some amount of indent

    BraceIdent(String), // {identifier, probably a misformed variable
    Variable(String), // {identifier}, identifier surrounded in curly braces; whitespace not allowed
    Ident(String), // any valid identifier or keyword
    Number(f64),
    NumberDot,

    OpenParen, // (
    CloseParen, // )
    OpenBrace, // {
    CloseBrace, // }
    Colon, // :
    ColonColon, // ::
    Plus, // +
    Star, // *
    Slash, // /
    Minus, // -
    Gt, // >
    Lt, // <
    GtEq, // >=
    LtEq, // <=
    Eq, // =

    // unexpected token for the interpreter
    Unknown,

    // end of file
    Eof,
}

pub fn tokenize(input: &str) -> impl Iterator<Item = Token> + Clone {
    let mut cursor = Cursor::new(input);
    std::iter::from_fn(move || {
        let token = cursor.advance_token();
        if token.kind != Eof { Some(token) } else { None }
    })
}

fn is_whitespace(c: char) -> bool {
    matches!(
        c,
        // End-of-line characters
        | '\u{000B}' // vertical tab
        | '\u{000C}' // form feed
        | '\u{000D}' // carriage return (\r)
        | '\u{0085}' // next line (from latin1)
        | '\u{2028}' // LINE SEPARATOR
        | '\u{2029}' // PARAGRAPH SEPARATOR

        // `Default_Ignorable_Code_Point` characters
        | '\u{200E}' // LEFT-TO-RIGHT MARK
        | '\u{200F}' // RIGHT-TO-LEFT MARK

        // Horizontal space characters
        | '\u{0009}'   // tab (\t)
        | '\u{0020}' // space
    )
}
fn starts_ident(c: char) -> bool {
    matches!(c,
        | 'a'..='z'
        | 'A'..='Z'
        | '_'
    )
}
fn continues_ident(c: char) -> bool {
    matches!(c,
        | '0'..='9'
        | 'a'..='z'
        | 'A'..='Z'
        | '_'
    )
}
fn is_digit(c: char) -> bool {
    matches!(c, '0'..='9')
}


const EOF_CHAR: char = '\0';
const ZERO: u8 = '0' as u8;

#[derive(Clone)]
pub struct Cursor<'a> {
    chars: Chars<'a>,
    len_remaining: usize,
    hit_newline: bool,
}

impl<'a> Cursor<'a> {
    pub fn new(input: &'a str) -> Self {
        Cursor {
            chars: input.chars(),
            len_remaining: input.len(),
            hit_newline: false,
        }
    }

    pub fn first(&mut self) -> char {
        self.chars.clone().next().unwrap_or(EOF_CHAR)
    }

    pub fn bump(&mut self) -> Option<char> {
        self.chars.next()
    }

    pub fn bump_if(&mut self, c: char) -> bool {
        if self.first() == c {
            self.bump();
            true
        } else { false}
    }

    // returns amount of already consumed characters
    pub fn pos_within_token(&mut self) -> u32 {
        (self.len_remaining - self.chars.as_str().len()) as u32
    }
    pub fn reset_pos_within_token(&mut self) {
        self.len_remaining = self.chars.as_str().len();
    }

    pub fn is_eof(&self) -> bool {
        self.chars.as_str().is_empty()
    }

    pub fn eat_while(&mut self, mut predicate: impl FnMut(char) -> bool) {
        while predicate(self.first()) && !self.is_eof() {
            self.bump();
        }
    }

    pub fn advance_token(&mut self) -> Token {
        let Some(first_char) = self.bump() else {
            return Token::new(TokenKind::Eof, 0);
        };

        let token_kind = match first_char {
            ' ' | '\t' if self.hit_newline => self.indentation(first_char),
            c if is_whitespace(c) => self.whitespace(),
            c if starts_ident(c) => self.ident(c),
            c if is_digit(c) => self.number(c),
            '\n' => {
                Newline
            },
            '{' => {
                if starts_ident(self.first()) {
                    self.variable()
                } else {
                    OpenBrace
                }
            },
            '+' => Plus,
            '*' => Star,
            '/' => Slash,
            '-' => Minus,
            '=' => Eq,
            '>' => {
                if self.bump_if('=') {
                    GtEq
                } else {
                    Gt
                }
            },
            '<' => {
                if self.bump_if('=') {
                    LtEq
                } else {
                    Lt
                }
            },
            ':' => {
                if self.bump_if(':') {
                    ColonColon
                } else {
                    Colon
                }
            },
            '(' => OpenParen,
            ')' => CloseParen,
            '}' => CloseBrace,
            _ => Unknown
        };

        if token_kind == Newline {
            self.hit_newline = true;
        } else {
            self.hit_newline = false;
        }
        let token = Token::new(token_kind, self.pos_within_token());
        self.reset_pos_within_token();

        token
    }

    fn indentation(&mut self, first_char: char) -> TokenKind {
        let mut indent_count: u32 = 0;
        if first_char == ' ' {
            indent_count += 1;
        } else if first_char == '\t' {
            indent_count += 4;
        }

        loop {
            match self.first() {
                ' ' => {
                    self.bump();
                    indent_count += 1;
                },
                '\t' => {
                    self.bump();
                    indent_count += 4;
                }
                _ => break,
            }
        }

        Indent(indent_count)
    }

    fn whitespace(&mut self) -> TokenKind {
        self.eat_while(is_whitespace);
        Whitespace
    }

    fn number(&mut self, first_char: char) -> TokenKind {
        let mut number: f64 = ((first_char as u8) - ZERO) as f64;
        while is_digit(self.first()) {
            // safe because is_digit confirms not EOF
            let digit = self.bump().unwrap();
            number *= 10.0;
            number += ((digit as u8) - ZERO) as f64;
        }
        if self.bump_if('.') {
            // start processing decimal part
            if !is_digit(self.first()) {
                return NumberDot;
            }
            let mut after_decimal_counter = 0;
            while is_digit(self.first()) {
                // safe because is_digit confirms not EOF
                let digit = self.bump().unwrap();
                after_decimal_counter += 1;
                number += ((digit as u8) - ZERO) as f64 * 10.0_f64.powi(-after_decimal_counter);
            }
        }

        Number(number)
    }

    fn variable(&mut self) -> TokenKind {
        let c = self.first();
        self.bump();
        let mut ident = c.to_string();
        ident += &self.eat_ident();
        if self.first() == '}' {
            self.bump();
        } else {
            return BraceIdent(ident);
        }

        Variable(ident)
    }
    fn ident(&mut self, c: char) -> TokenKind {
        let mut ident = c.to_string();
        ident += &self.eat_ident();

        Ident(ident)
    }
    fn eat_ident(&mut self) -> String {
        let mut ident = String::new();
        while continues_ident(self.first()) {
            // unwrap is safe because continues_ident guarantees no EOF
            ident.push(self.bump().unwrap());
        }

        ident
    }
}