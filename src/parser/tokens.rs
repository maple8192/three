use std::{iter::Enumerate, ops::Range, slice::Iter};

use nom::{Input, Needed};

use crate::token::{LexError, Token};

#[derive(Debug, Clone)]
pub struct Tokens<'a, 'b>(&'b [(Result<Token<'a>, LexError>, Range<usize>)]);

impl<'a, 'b> Tokens<'a, 'b> {
    pub fn new(tokens: &'b [(Result<Token<'a>, LexError>, Range<usize>)]) -> Self {
        Self(tokens)
    }

    pub fn head(&self) -> Option<&'b (Result<Token<'a>, LexError>, Range<usize>)> {
        self.0.first()
    }

    pub fn tail(&self) -> Tokens<'a, 'b> {
        Tokens(&self.0[1..])
    }
}

impl<'a, 'b> Input for Tokens<'a, 'b> {
    type Item = &'b (Result<Token<'a>, LexError>, Range<usize>);
    type Iter = Iter<'b, (Result<Token<'a>, LexError>, Range<usize>)>;
    type IterIndices = Enumerate<Self::Iter>;

    fn input_len(&self) -> usize {
        self.0.len()
    }

    fn take(&self, index: usize) -> Self {
        Tokens(&self.0[..index])
    }

    fn take_from(&self, index: usize) -> Self {
        Tokens(&self.0[index..])
    }

    fn take_split(&self, index: usize) -> (Self, Self) {
        let (p, s) = self.0.split_at(index);
        (Tokens(p), Tokens(s))
    }

    fn position<P>(&self, predicate: P) -> Option<usize>
    where
        P: Fn(Self::Item) -> bool,
    {
        self.0.iter().position(predicate)
    }

    fn iter_elements(&self) -> Self::Iter {
        self.0.iter()
    }

    fn iter_indices(&self) -> Self::IterIndices {
        self.0.iter().enumerate()
    }

    fn slice_index(&self, count: usize) -> Result<usize, nom::Needed> {
        if self.0.len() >= count {
            Ok(count)
        } else {
            Err(Needed::new(count - self.0.len()))
        }
    }
}
