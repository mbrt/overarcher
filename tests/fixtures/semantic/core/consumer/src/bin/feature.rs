pub fn from_feature_binary() -> semantic_provider::Record {
    semantic_consumer::feature_active()
}

fn main() {
    let _ = from_feature_binary();
}
