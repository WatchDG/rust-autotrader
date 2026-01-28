use crate::OrderId;

pub trait OrderIdGetter {
    type Id;

    fn order_id(&self) -> &OrderId<Self::Id>;
}
