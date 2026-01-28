use crate::{CurrencyId, MoneyAmount};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Money<A, C> {
    amount: MoneyAmount<A>,
    currency: CurrencyId<C>,
}
