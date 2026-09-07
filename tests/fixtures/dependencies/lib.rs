pub mod consumer {
    pub struct Consumer { pub selection: crate::selected::Selected }
}
pub mod selected {
    use crate::unrelated::Unused;
    pub struct Selected { pub value: crate::dependency::Dependency }
    impl Selected {
        pub fn run(&self) { crate::dependency::Dependency::read(); crate::dependency::Dependency::read(); }
    }
    pub fn helper() -> crate::dependency::Dependency { unimplemented!() }
    pub fn unresolved() -> Unknown { unimplemented!() }
}
pub mod dependency {
    pub struct Dependency { pub next: crate::transitive::Transitive }
    impl Dependency {
        pub fn read() {}
        pub fn reciprocal(&self) -> crate::selected::Selected { unimplemented!() }
    }
}
pub mod transitive { pub struct Transitive; }
pub mod unrelated { pub struct Unused; }
pub mod isolated { pub struct Alone; }
