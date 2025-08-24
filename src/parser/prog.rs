use nom::{
    IResult, Parser,
    combinator::{eof, map},
    multi::many0,
    sequence::terminated,
};

use crate::{
    ast::program::Program,
    parser::{ParserError, Tokens, stmt::parse_stmt},
};

pub fn parse_prog<'a, 'b>(
    tokens: Tokens<'a, 'b>,
) -> IResult<Tokens<'a, 'b>, Program<'a>, ParserError<'a>> {
    map(terminated(many0(parse_stmt), eof), Program::new).parse(tokens)
}
