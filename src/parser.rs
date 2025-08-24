use logos::Logos;
use nom::error::{ErrorKind, ParseError};
use thiserror::Error;

use crate::{
    ast::program::Program,
    parser::{prog::parse_prog, tokens::Tokens},
    token::{LexError, Token},
};

mod expr;
mod prim;
mod primitive;
mod prog;
mod stmt;
mod term;
mod tokens;
mod unary;

#[derive(Debug, Error, PartialEq)]
pub enum ParserError<'a> {
    #[error("expected {1}, but found {0:?}")]
    Unexpected(Token<'a>, String),
    #[error(transparent)]
    LexError(#[from] LexError),
    #[error("expected {0}, but found eof")]
    Eof(String),
    #[error("error {0:?} occurred during parsing {1:?}")]
    Nom(ErrorKind, Option<Token<'a>>),
}

impl<'a, 'b> ParseError<Tokens<'a, 'b>> for ParserError<'a> {
    fn from_error_kind(item: Tokens<'a, 'b>, kind: ErrorKind) -> Self {
        ParserError::Nom(kind, item.head().map(|(r, _)| r.clone().unwrap()))
    }

    fn append(_: Tokens, _: ErrorKind, other: Self) -> Self {
        other
    }
}

pub fn parse(src: &str) -> Result<Program<'_>, ParserError<'_>> {
    let lexer = Token::lexer(src);
    let tokens = lexer.spanned().collect::<Vec<_>>();
    match parse_prog(Tokens::new(&tokens)) {
        Ok((_, p)) => Ok(p),
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => Err(e),
        Err(nom::Err::Incomplete(_)) => {
            Err(ParserError::Eof("unexpected end of input".to_string()))
        }
    }
}
