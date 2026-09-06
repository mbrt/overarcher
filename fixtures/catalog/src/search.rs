// Page is accessible and imported, but Query does not use it.
#[allow(unused_imports)]
use crate::storage::{Page, Store};

pub struct Query {
    pub store: Store,
}

impl Query {
    pub fn run(&self) -> u8 {
        Store::get(&self.store)
    }
}
