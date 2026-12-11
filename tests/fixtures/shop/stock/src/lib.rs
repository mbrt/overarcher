pub mod ledger;
mod store;

pub use store::Item;

pub trait Priced {
    fn price(&self) -> u64;
}

impl Priced for u32 {
    fn price(&self) -> u64 {
        u64::from(*self)
    }
}

pub mod dup {
    pub fn x() {}
}

pub fn dup() {}

pub enum Kind {
    A,
    B,
}

#[repr(u8)]
pub enum Code {
    Ok = 1,
}

#[non_exhaustive]
pub struct Opts {
    pub x: u32,
}

pub const DEF: Opts = Opts { x: 4 };

pub const FMT: &str = "{} items";

/// A count with a public field.
pub struct Count(pub u64);

/// A wrapper with a private field.
pub struct Wrap(u32);

macro_rules! from_int {
    ($($t:ty),*) => {
        $(impl From<$t> for Count {
            fn from(value: $t) -> Self {
                Count(u64::from(value))
            }
        })*
    };
}

from_int!(u8, u16);
