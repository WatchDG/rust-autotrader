#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId<T>(T);

impl<T> OrderId<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
}
