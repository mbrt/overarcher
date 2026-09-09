use crate::storage::Store;
#[allow(unused_imports)]
use crate::unrelated::Unused;

pub struct Query {
    pub store: Store,
}

impl Query {
    pub fn run(&self) {
        let _ = Store::fetch();
    }
}
