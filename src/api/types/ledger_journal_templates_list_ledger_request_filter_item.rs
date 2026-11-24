pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JournalTemplatesListLedgerRequestFilterItem {
    #[serde(default)]
    pub field: String,
    pub op: JournalTemplatesListLedgerRequestFilterItemOp,
    pub value: JournalTemplatesListLedgerRequestFilterItemValue,
}

impl JournalTemplatesListLedgerRequestFilterItem {
    pub fn builder() -> JournalTemplatesListLedgerRequestFilterItemBuilder {
        <JournalTemplatesListLedgerRequestFilterItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct JournalTemplatesListLedgerRequestFilterItemBuilder {
    field: Option<String>,
    op: Option<JournalTemplatesListLedgerRequestFilterItemOp>,
    value: Option<JournalTemplatesListLedgerRequestFilterItemValue>,
}

impl JournalTemplatesListLedgerRequestFilterItemBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn op(mut self, value: JournalTemplatesListLedgerRequestFilterItemOp) -> Self {
        self.op = Some(value);
        self
    }

    pub fn value(mut self, value: JournalTemplatesListLedgerRequestFilterItemValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`JournalTemplatesListLedgerRequestFilterItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field`](JournalTemplatesListLedgerRequestFilterItemBuilder::field)
    /// - [`op`](JournalTemplatesListLedgerRequestFilterItemBuilder::op)
    /// - [`value`](JournalTemplatesListLedgerRequestFilterItemBuilder::value)
    pub fn build(self) -> Result<JournalTemplatesListLedgerRequestFilterItem, BuildError> {
        Ok(JournalTemplatesListLedgerRequestFilterItem {
            field: self
                .field
                .ok_or_else(|| BuildError::missing_field("field"))?,
            op: self.op.ok_or_else(|| BuildError::missing_field("op"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
