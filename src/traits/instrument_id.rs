use crate::InstrumentId;

pub trait InstrumentIdGetter {
    type Id;

    fn instrument_id(&self) -> &InstrumentId<Self::Id>;
}
