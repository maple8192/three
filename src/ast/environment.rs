use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct Environment<'a> {
    vars: HashMap<&'a str, isize>,
}

impl<'a> Environment<'a> {
    pub fn put(&mut self, name: &'a str, value: isize) {
        self.vars.insert(name, value);
    }

    pub fn get(&mut self, name: &str) -> Option<isize> {
        self.vars.get(name).copied()
    }
}
