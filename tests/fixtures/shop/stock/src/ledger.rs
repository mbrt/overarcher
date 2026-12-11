mod entry;

pub enum Change {
    Added { count: u32 },
    Removed(u32),
}

pub fn record(change: Change) -> u32 {
    entry::size(&change)
}
