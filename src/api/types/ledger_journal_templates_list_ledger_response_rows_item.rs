pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct JournalTemplatesListLedgerResponseRowsItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub lines: Vec<JournalTemplatesListLedgerResponseRowsItemLinesItem>,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
}

impl JournalTemplatesListLedgerResponseRowsItem {
    pub fn builder() -> JournalTemplatesListLedgerResponseRowsItemBuilder {
        <JournalTemplatesListLedgerResponseRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct JournalTemplatesListLedgerResponseRowsItemBuilder {
    id: Option<String>,
    name: Option<String>,
    description: Option<String>,
    lines: Option<Vec<JournalTemplatesListLedgerResponseRowsItemLinesItem>>,
    created_at: Option<DateTime<FixedOffset>>,
}

impl JournalTemplatesListLedgerResponseRowsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn lines(
        mut self,
        value: Vec<JournalTemplatesListLedgerResponseRowsItemLinesItem>,
    ) -> Self {
        self.lines = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`JournalTemplatesListLedgerResponseRowsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](JournalTemplatesListLedgerResponseRowsItemBuilder::id)
    /// - [`name`](JournalTemplatesListLedgerResponseRowsItemBuilder::name)
    /// - [`lines`](JournalTemplatesListLedgerResponseRowsItemBuilder::lines)
    /// - [`created_at`](JournalTemplatesListLedgerResponseRowsItemBuilder::created_at)
    pub fn build(self) -> Result<JournalTemplatesListLedgerResponseRowsItem, BuildError> {
        Ok(JournalTemplatesListLedgerResponseRowsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            description: self.description,
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
        })
    }
}
