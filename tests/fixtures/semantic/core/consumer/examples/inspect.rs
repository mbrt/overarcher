pub fn from_example(record: &semantic_provider::Record) -> usize {
    record.amount()
}

fn main() {
    let _ = from_example(&semantic_provider::Record::new(7));
}
