use super::Change;

pub(super) fn size(change: &Change) -> u32 {
    match change {
        Change::Added { count } | Change::Removed(count) => *count,
    }
}
