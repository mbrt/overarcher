pub mod ledger;
mod store;

pub use store::Item;

pub trait Priced {
    fn price(&self) -> u64;
}
