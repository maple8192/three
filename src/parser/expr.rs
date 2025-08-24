use nom::{
    IResult, Parser,
    branch::alt,
    combinator::{map, value},
    multi::many0,
    sequence::pair,
};

use crate::{
    ast::expression::{Binary, BinaryOp, Node},
    parser::{ParserError, Tokens, primitive::token, term::parse_term},
    token::Token,
};

pub fn parse_expr<'a, 'b>(
    tokens: Tokens<'a, 'b>,
) -> IResult<Tokens<'a, 'b>, Node<'a>, ParserError<'a>> {
    map(
        pair(
            parse_term,
            many0(pair(
                alt((
                    value(BinaryOp::Add, token(Token::Add)),
                    value(BinaryOp::Sub, token(Token::Sub)),
                )),
                parse_term,
            )),
        ),
        |(first, rest)| {
            rest.into_iter()
                .fold(first, |lhs, (op, rhs)| Node::Bin(Binary::new(op, lhs, rhs)))
        },
    )
    .parse(tokens)
}
