use provider::api::Record;

pub struct Reader {
    pub record: Record,
}

impl Reader {
    pub fn run(&self, record: Record) -> Record {
        // Repeated same-line calls exercise duplicate evidence, not just sets.
        Record::read(record); Record::read(record);
        // Deliberately incomplete source: preserve unresolved observations.
        Missing::new();
        record.unknown();
        record
    }
}

pub mod nested {
    pub struct Inner {
        pub record: provider::api::Record,
    }
}
