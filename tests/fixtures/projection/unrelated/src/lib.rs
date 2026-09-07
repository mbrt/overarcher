// An unresolved use outside a focused scope must not enter its coverage count.
pub fn isolated() {
    MissingElsewhere::new();
}
