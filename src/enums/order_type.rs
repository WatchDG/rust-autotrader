use crate::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OrderType<A, C> {
    Limit { price: Money<A, C> },
    Market,
}
