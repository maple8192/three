use nom::IResult;

use crate::{
    parser::{ParserError, Tokens},
    token::Token,
};

pub fn token<'a: 'b, 'b>(
    token: Token<'a>,
) -> impl Fn(Tokens<'a, 'b>) -> IResult<Tokens<'a, 'b>, (), ParserError<'a>> {
    move |tokens| match tokens.head() {
        Some((Ok(t), _)) if t == &token => Ok((tokens.tail(), ())),
        Some((Ok(t), _)) => Err(nom::Err::Error(ParserError::Unexpected(
            token,
            format!("{t:?}"),
        ))),
        Some((Err(err), _)) => Err(nom::Err::Failure(ParserError::LexError(err.clone()))),
        None => Err(nom::Err::Error(ParserError::Eof(format!("{token:?}")))),
    }
}

pub fn num<'a, 'b>(tokens: Tokens<'a, 'b>) -> IResult<Tokens<'a, 'b>, isize, ParserError<'a>> {
    match &tokens.head() {
        Some((Ok(Token::Num(n)), _)) => Ok((tokens.tail(), *n)),
        Some((Ok(t), _)) => Err(nom::Err::Error(ParserError::Unexpected(*t, format!("")))),
        Some((Err(err), _)) => Err(nom::Err::Failure(ParserError::LexError(err.clone()))),
        None => Err(nom::Err::Error(ParserError::Eof("Number".to_string()))),
    }
}

pub fn ident<'a, 'b>(tokens: Tokens<'a, 'b>) -> IResult<Tokens<'a, 'b>, &'a str, ParserError<'a>> {
    match &tokens.head() {
        Some((Ok(Token::Ident(s)), _)) => Ok((tokens.tail(), s)),
        Some((Ok(t), _)) => Err(nom::Err::Error(ParserError::Unexpected(*t, format!("")))),
        Some((Err(err), _)) => Err(nom::Err::Failure(ParserError::LexError(err.clone()))),
        None => Err(nom::Err::Error(ParserError::Eof("Identifier".to_string()))),
    }
}
