#[allow(unused_imports)]
use semantic_provider::records::{UnusedImport, make_record};
use semantic_provider::{Mode, ReadValue, Record};

pub fn direct_edges(record: &Record) -> usize {
    record.amount() + record.value
}

pub fn external_method(value: &str) -> bool {
    value.is_empty()
}

pub struct Reader {
    pub record: Record,
}

impl ReadValue for Reader {
    fn read_value(&self) -> usize {
        self.record.amount()
    }
}

pub fn dynamic_dispatch(reader: &dyn ReadValue) -> usize {
    reader.read_value()
}

pub fn generic_dispatch<T: ReadValue>(value: &T) -> usize {
    value.read_value()
}

pub fn generic_identity<T>(value: T) -> T {
    value
}

pub fn local_shadow() -> usize {
    let make_record = || 29;
    make_record()
}

pub fn value_paths() -> usize {
    let factory = semantic_provider::records::make_record;
    let _record = factory();
    semantic_provider::records::DEFAULT_AMOUNT + semantic_provider::records::STATIC_AMOUNT
}

mod private_glob {
    use semantic_provider::records::*;

    pub fn via_private_glob() -> Record {
        make_record()
    }
}

pub fn via_block_glob() -> Record {
    use semantic_provider::records::*;
    make_record()
}

pub fn via_enum_glob() -> Mode {
    use semantic_provider::records::Mode::*;
    Production
}

macro_rules! record_amount {
    ($record:expr) => {
        $record.amount()
    };
}

pub fn through_macro(record: &Record) -> usize {
    record_amount!(record)
}

pub fn choose_runtime() {
    let _ = semantic_provider::runtime::selected_mode();
}

#[cfg(feature = "extra")]
pub fn feature_active() -> Record {
    Record::new(23)
}

pub fn retain_private_example() -> Record {
    private_glob::via_private_glob()
}

#[cfg(test)]
mod unit_tests {
    pub struct UnitTestOnly;

    #[test]
    fn unit_test_only() {
        let _ = super::direct_edges(&semantic_provider::Record::new(3));
    }
}
