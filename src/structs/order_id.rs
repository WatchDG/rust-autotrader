#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId<T>(T);

impl<T> OrderId<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
}

impl<T> crate::OrderIdGetter for OrderId<T> {
    type Id = T;

    fn order_id(&self) -> &OrderId<T> {
        self
    }
}
