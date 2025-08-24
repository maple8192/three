use logos::Logos;

use crate::{
    ast::program::Program,
    parser::{prog::parse_prog, tokens::Tokens},
    token::Token,
};

mod expr;
mod prim;
mod primitive;
mod prog;
mod stmt;
mod term;
mod tokens;
mod unary;

pub fn parse(src: &str) -> Result<Program<'_>, ()> {
    let lexer = Token::lexer(src);
    let tokens = lexer.spanned().collect::<Vec<_>>();
    parse_prog(Tokens::new(&tokens))
        .map(|(_, p)| p)
        .map_err(|_| ())
}
