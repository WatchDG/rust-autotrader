#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CurrencyId<T>(T);

impl<T> CurrencyId<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
}
