use nom::{
    IResult, Parser,
    branch::alt,
    combinator::{map, value},
    multi::many0,
    sequence::pair,
};

use crate::{
    ast::expression::{Binary, BinaryOp, Node},
    parser::{ParserError, Tokens, primitive::token, unary::parse_unary},
    token::Token,
};

pub fn parse_term<'a, 'b>(
    tokens: Tokens<'a, 'b>,
) -> IResult<Tokens<'a, 'b>, Node<'a>, ParserError<'a>> {
    map(
        pair(
            parse_unary,
            many0(pair(
                alt((
                    value(BinaryOp::Mul, token(Token::Mul)),
                    value(BinaryOp::Div, token(Token::Div)),
                    value(BinaryOp::Mod, token(Token::Mod)),
                )),
                parse_unary,
            )),
        ),
        |(first, rest)| {
            rest.into_iter()
                .fold(first, |lhs, (op, rhs)| Node::Bin(Binary::new(op, lhs, rhs)))
        },
    )
    .parse(tokens)
}
