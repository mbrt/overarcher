#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub name: String,
    pub(crate) cost: u64,
    secret: u8,
}

impl Item {
    pub fn new(name: &str) -> Self {
        Item { name: name.to_owned(), cost: 1, secret: 0 }
    }
}

impl crate::Priced for Item {
    fn price(&self) -> u64 {
        self.cost
    }
}

/// Shared by the modules of the crate, but not exported.
pub struct Shelf;

fn private_helper() {}
