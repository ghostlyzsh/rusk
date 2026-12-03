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

    Ident(String), // any valid identifier or keyword

    OpenParen, // (
    CloseParen, // )
    OpenBrace, // {
    CloseBrace, // }
    Colon, // :
    Plus, // +
    Star, // *
    Slash, // /
    Minus, // -
    Gt, // >
    Lt, // <
    Eq, // =

    // unexpected token for the interpreter
    Unknown,

    // end of file
    Eof,
}

pub fn tokenize(input: &str) -> impl Iterator<Item = Token> {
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


const EOF_CHAR: char = '\0';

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
            '\n' => {
                Newline
            },
            '+' => Plus,
            '*' => Star,
            '/' => Slash,
            '-' => Minus,
            '=' => Eq,
            '>' => Gt,
            '<' => Lt,
            ':' => Colon,
            '(' => OpenParen,
            ')' => CloseParen,
            '{' => OpenBrace,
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
    fn ident(&mut self, c: char) -> TokenKind {
        let mut ident = c.to_string();
        while continues_ident(self.first()) {
            // unwrap is safe because continues_ident guarantees no EOF
            ident.push(self.bump().unwrap());
        }

        Ident(ident)
    }
}