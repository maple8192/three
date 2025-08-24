use std::num::ParseIntError;

use logos::{Lexer, Logos};
use thiserror::Error;

#[derive(Debug, Logos, Clone, Copy, PartialEq, Eq)]
#[logos(skip(r"[\t\n\v\f\r ]+"))]
#[logos(skip(r"//[^\n]*"))]
#[logos(skip(r"/\*([^*]|\*[^/])*\*/"))]
#[logos(error = LexError)]
#[rustfmt::skip]
pub enum Token<'a> {
    // Keywords
    #[token("print")] Print,

    // Operators
    #[token("+")] Add,
    #[token("-")] Sub,
    #[token("*")] Mul,
    #[token("/")] Div,
    #[token("%")] Mod,
    #[token("=")] Asg,

    // Punctuations
    #[token("(")] LParen,
    #[token(")")] RParen,
    #[token(";")] Semi,

    // Others
    #[regex(r"[0-9]+", num)]
    Num(isize),
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", ident)]
    Ident(&'a str),
}

fn num<'a>(lex: &mut Lexer<'a, Token<'a>>) -> Result<isize, ParseIntError> {
    lex.slice().parse()
}

fn ident<'a>(lex: &mut Lexer<'a, Token<'a>>) -> &'a str {
    lex.slice()
}

#[derive(Debug, Error, Clone, PartialEq, Default)]
pub enum LexError {
    #[error(transparent)]
    ParseNum(#[from] ParseIntError),
    #[default]
    #[error("unknown token")]
    UnknownToken,
}
