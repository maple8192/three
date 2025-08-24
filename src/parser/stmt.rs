use nom::{
    IResult, Parser,
    branch::alt,
    combinator::{map, opt, value},
    sequence::{pair, terminated},
};

use crate::{
    ast::statement::{Assignment, Statement},
    parser::{
        ParserError, Tokens,
        expr::parse_expr,
        primitive::{ident, token},
    },
    token::Token,
};

pub fn parse_stmt<'a, 'b>(
    tokens: Tokens<'a, 'b>,
) -> IResult<Tokens<'a, 'b>, Statement<'a>, ParserError<'a>> {
    map(
        pair(
            opt(alt((
                map(terminated(ident, token(Token::Asg)), Ok),
                value(Err(()), token(Token::Print)),
            ))),
            terminated(parse_expr, token(Token::Semi)),
        ),
        |(s, expr)| match s {
            Some(Ok(var)) => Statement::Asgn(Assignment::new(var, expr)),
            Some(Err(())) => Statement::Print(expr),
            None => Statement::Expr(expr),
        },
    )
    .parse(tokens)
}
