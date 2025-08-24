use crate::parser::parse;

mod ast;
mod parser;
mod token;

pub fn run(src: &str) {
    parse(src).unwrap().eval();
}
