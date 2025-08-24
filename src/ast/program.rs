use crate::ast::{environment::Environment, statement::Statement};

#[derive(Debug)]
pub struct Program<'a> {
    stmts: Vec<Statement<'a>>,
}

impl<'a> Program<'a> {
    pub fn new(stmts: Vec<Statement<'a>>) -> Self {
        Self { stmts }
    }

    pub fn eval(&self) {
        let mut env = Environment::default();
        for stmt in &self.stmts {
            stmt.eval(&mut env);
        }
    }
}
