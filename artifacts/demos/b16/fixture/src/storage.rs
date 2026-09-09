pub struct Store {
    pub log: crate::telemetry::Log,
}

impl Store {
    pub fn fetch() {}

    pub fn notify(_query: &crate::search::Query) {}
}
