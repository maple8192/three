use crate::ast::{environment::Environment, expression::Node};

#[derive(Debug)]
pub enum Statement<'a> {
    Asgn(Assignment<'a>),
    Print(Node<'a>),
    Expr(Node<'a>),
}

#[derive(Debug)]
pub struct Assignment<'a> {
    var: &'a str,
    expr: Node<'a>,
}

impl<'a> Assignment<'a> {
    pub fn new(var: &'a str, expr: Node<'a>) -> Self {
        Self { var, expr }
    }
}

impl<'a> Statement<'a> {
    pub fn eval(&self, env: &mut Environment<'a>) {
        match self {
            Statement::Asgn(Assignment { var, expr }) => {
                let value = expr.eval(env);
                env.put(var, value);
            }
            Statement::Print(expr) => println!("{}", expr.eval(env)),
            Statement::Expr(expr) => {
                expr.eval(env);
            }
        }
    }
}
