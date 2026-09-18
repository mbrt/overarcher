pub struct Record {
    pub value: usize,
}

impl Record {
    pub fn new(value: usize) -> Self {
        Self { value }
    }

    pub fn amount(&self) -> usize {
        self.value
    }
}

pub trait ReadValue {
    fn read_value(&self) -> usize;
}

pub enum Mode {
    Production,
    Simulation,
}

pub const DEFAULT_AMOUNT: usize = 17;
pub static STATIC_AMOUNT: usize = 19;

pub fn make_record() -> Record {
    Record::new(DEFAULT_AMOUNT)
}

pub struct UnusedImport;
