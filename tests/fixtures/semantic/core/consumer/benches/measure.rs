pub fn from_benchmark(record: &semantic_provider::Record) -> usize {
    record.amount()
}

fn main() {
    let _ = from_benchmark(&semantic_provider::Record::new(11));
}
