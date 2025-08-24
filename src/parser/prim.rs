use nom::{IResult, Parser, branch::alt, combinator::map, sequence::delimited};

use crate::{
    ast::expression::Node,
    parser::{
        ParserError, Tokens,
        expr::parse_expr,
        primitive::{ident, num, token},
    },
    token::Token,
};

pub fn parse_prim<'a, 'b>(
    tokens: Tokens<'a, 'b>,
) -> IResult<Tokens<'a, 'b>, Node<'a>, ParserError<'a>> {
    alt((
        map(num, Node::Num),
        map(ident, Node::Id),
        delimited(token(Token::LParen), parse_expr, token(Token::RParen)),
    ))
    .parse(tokens)
}
