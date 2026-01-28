#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MoneyAmount<T>(T);

impl<T> MoneyAmount<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
}
