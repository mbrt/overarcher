pub struct CloneLeaf;

impl Clone for CloneLeaf {
    fn clone(&self) -> Self {
        CloneLeaf
    }
}

#[derive(Clone)]
pub struct CloneHolder {
    pub leaf: CloneLeaf,
}
