#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderQuantity<T>(T);

impl<T> OrderQuantity<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
}
