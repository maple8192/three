use nom::IResult;

use crate::{parser::Tokens, token::Token};

pub fn token<'a: 'b, 'b>(
    token: Token<'a>,
) -> impl Fn(Tokens<'a, 'b>) -> IResult<Tokens<'a, 'b>, (), ()> {
    move |tokens| match tokens.head() {
        Some((Ok(t), _)) if t == &token => Ok((tokens.tail(), ())),
        Some((Ok(_), _)) => Err(nom::Err::Error(())),
        Some((Err(_), _)) => Err(nom::Err::Failure(())),
        None => Err(nom::Err::Error(())),
    }
}

pub fn num<'a, 'b>(tokens: Tokens<'a, 'b>) -> IResult<Tokens<'a, 'b>, isize, ()> {
    match &tokens.head() {
        Some((Ok(Token::Num(n)), _)) => Ok((tokens.tail(), *n)),
        Some((Ok(_), _)) => Err(nom::Err::Error(())),
        Some((Err(_), _)) => Err(nom::Err::Failure(())),
        None => Err(nom::Err::Error(())),
    }
}

pub fn ident<'a, 'b>(tokens: Tokens<'a, 'b>) -> IResult<Tokens<'a, 'b>, &'a str, ()> {
    match &tokens.head() {
        Some((Ok(Token::Ident(s)), _)) => Ok((tokens.tail(), s)),
        Some((Ok(_), _)) => Err(nom::Err::Error(())),
        Some((Err(_), _)) => Err(nom::Err::Failure(())),
        None => Err(nom::Err::Error(())),
    }
}
