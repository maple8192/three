use crate::parser::parse;

mod ast;
mod parser;
mod token;

pub fn run(src: &str) {
    let ast = match parse(src) {
        Ok(ast) => ast,
        Err(err) => {
            println!("{err}");
            return;
        }
    };
    ast.eval();
}
