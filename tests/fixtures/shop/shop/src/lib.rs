mod cart;

pub use cart::Cart;
pub use stock::ledger;
pub use stock::Item as StockItem;

/// The number of items in a full cart.
pub const CART_LIMIT: usize = 8;

pub(crate) fn audit(cart: &Cart) -> bool {
    cart.len() <= CART_LIMIT
}
