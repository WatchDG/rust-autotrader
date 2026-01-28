use crate::{InstrumentIdGetter, OrderIdGetter, OrderQuantity, OrderSide, OrderType};

#[derive(Debug, Clone)]
pub enum StrategyAction<A, C, I, O>
where
    I: InstrumentIdGetter,
    O: OrderIdGetter,
{
    PlaceOrder {
        instrument: I,
        side: OrderSide,
        order_type: OrderType<A, C>,
        quantity: OrderQuantity<A>,
    },
    CancelOrder(O),
    DoNothing,
}
