pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct JournalTemplatesListLedgerRequestSortItem {
    #[serde(default)]
    pub field: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<JournalTemplatesListLedgerRequestSortItemDir>,
}

impl JournalTemplatesListLedgerRequestSortItem {
    pub fn builder() -> JournalTemplatesListLedgerRequestSortItemBuilder {
        <JournalTemplatesListLedgerRequestSortItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct JournalTemplatesListLedgerRequestSortItemBuilder {
    field: Option<String>,
    dir: Option<JournalTemplatesListLedgerRequestSortItemDir>,
}

impl JournalTemplatesListLedgerRequestSortItemBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn dir(mut self, value: JournalTemplatesListLedgerRequestSortItemDir) -> Self {
        self.dir = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`JournalTemplatesListLedgerRequestSortItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field`](JournalTemplatesListLedgerRequestSortItemBuilder::field)
    pub fn build(self) -> Result<JournalTemplatesListLedgerRequestSortItem, BuildError> {
        Ok(JournalTemplatesListLedgerRequestSortItem {
            field: self
                .field
                .ok_or_else(|| BuildError::missing_field("field"))?,
            dir: self.dir,
        })
    }
}
