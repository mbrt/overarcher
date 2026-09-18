pub fn from_binary(record: &semantic_provider::Record) -> usize {
    semantic_consumer::direct_edges(record)
}

fn main() {
    let _ = from_binary(&semantic_provider::Record::new(5));
}
