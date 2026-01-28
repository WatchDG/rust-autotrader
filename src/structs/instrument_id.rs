#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InstrumentId<T>(T);

impl<T> InstrumentId<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
}

impl<T> crate::InstrumentIdGetter for InstrumentId<T> {
    type Id = T;

    fn instrument_id(&self) -> &InstrumentId<T> {
        self
    }
}
