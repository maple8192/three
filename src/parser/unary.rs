use nom::{
    IResult, Parser,
    branch::alt,
    combinator::{map, opt, value},
    sequence::pair,
};

use crate::{
    ast::expression::{Node, Unary, UnaryOp},
    parser::{ParserError, Tokens, prim::parse_prim, primitive::token},
    token::Token,
};

pub fn parse_unary<'a, 'b>(
    tokens: Tokens<'a, 'b>,
) -> IResult<Tokens<'a, 'b>, Node<'a>, ParserError<'a>> {
    map(
        pair(
            opt(alt((
                value(None, token(Token::Add)),
                value(Some(()), token(Token::Sub)),
            ))),
            parse_prim,
        ),
        |(s, n)| match s.flatten() {
            Some(()) => Node::Un(Unary::new(UnaryOp::Neg, n)),
            None => n,
        },
    )
    .parse(tokens)
}
