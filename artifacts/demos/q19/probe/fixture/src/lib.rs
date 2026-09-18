pub struct Leaf;
impl Clone for Leaf {
    fn clone(&self) -> Self { Leaf }
}
#[derive(Clone)]
pub struct Holder { pub leaf: Leaf }
pub fn clone_holder(value: &Holder) -> Holder { value.clone() }
