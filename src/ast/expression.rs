use crate::ast::environment::Environment;

#[derive(Debug)]
pub enum Node<'a> {
    Bin(Binary<'a>),
    Un(Unary<'a>),
    Num(isize),
    Id(&'a str),
}

#[derive(Debug)]
pub struct Binary<'a> {
    op: BinaryOp,
    lhs: Box<Node<'a>>,
    rhs: Box<Node<'a>>,
}

impl<'a> Binary<'a> {
    pub fn new(op: BinaryOp, lhs: Node<'a>, rhs: Node<'a>) -> Self {
        Self {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

#[derive(Debug)]
pub struct Unary<'a> {
    op: UnaryOp,
    node: Box<Node<'a>>,
}

impl<'a> Unary<'a> {
    pub fn new(op: UnaryOp, node: Node<'a>) -> Self {
        Self {
            op,
            node: Box::new(node),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
}

impl Node<'_> {
    pub fn eval(&self, env: &mut Environment) -> isize {
        match self {
            Node::Bin(bin) => bin.eval(env),
            Node::Un(un) => un.eval(env),
            Node::Num(n) => *n,
            Node::Id(name) => env.get(name).unwrap(),
        }
    }
}

impl Binary<'_> {
    pub fn eval(&self, env: &mut Environment) -> isize {
        let lhs = self.lhs.eval(env);
        let rhs = self.rhs.eval(env);
        match self.op {
            BinaryOp::Add => lhs + rhs,
            BinaryOp::Sub => lhs - rhs,
            BinaryOp::Mul => lhs * rhs,
            BinaryOp::Div => lhs / rhs,
            BinaryOp::Mod => lhs % rhs,
        }
    }
}

impl Unary<'_> {
    pub fn eval(&self, env: &mut Environment) -> isize {
        let n = self.node.eval(env);
        match self.op {
            UnaryOp::Neg => -n,
        }
    }
}
