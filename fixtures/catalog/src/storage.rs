pub mod btree;

// Re-exporting Page makes it available without creating an actual use.
pub use btree::Page;

pub struct Store {
    page: Page,
}

impl Store {
    pub fn get(&self) -> u8 {
        Page::decode(&self.page)
    }
}
