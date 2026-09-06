pub struct Page {
    pub value: u8,
}

impl Page {
    pub fn decode(&self) -> u8 {
        self.value
    }
}
