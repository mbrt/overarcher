mod cart;
mod inner;

pub use cart::Cart;
pub use inner::*;
pub use stock::Item as StockItem;
pub use stock::Kind::*;
pub use stock::{dup, ledger};
pub use std::collections::*;
pub use std::fmt::Write as _;
pub use std::io::Write as _;

/// The number of items in a full cart.
pub const CART_LIMIT: usize = 8;

/// A local item hides the item of a glob import with the same name.
pub fn f() -> u32 {
    1
}

pub(crate) fn audit(cart: &Cart) -> bool {
    cart.len() <= CART_LIMIT
}

struct RootPrivate {
    field: u8,
}

fn root_private() -> u8 {
    RootPrivate { field: 0 }.field
}

trait Hidden {}

impl Hidden for Cart {}
