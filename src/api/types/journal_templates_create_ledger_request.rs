pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct JournalTemplatesCreateLedgerRequest {
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub lines: Vec<JournalTemplatesCreateLedgerRequestLinesItem>,
}

impl JournalTemplatesCreateLedgerRequest {
    pub fn builder() -> JournalTemplatesCreateLedgerRequestBuilder {
        <JournalTemplatesCreateLedgerRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct JournalTemplatesCreateLedgerRequestBuilder {
    name: Option<String>,
    description: Option<String>,
    lines: Option<Vec<JournalTemplatesCreateLedgerRequestLinesItem>>,
}

impl JournalTemplatesCreateLedgerRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn lines(mut self, value: Vec<JournalTemplatesCreateLedgerRequestLinesItem>) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`JournalTemplatesCreateLedgerRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](JournalTemplatesCreateLedgerRequestBuilder::name)
    /// - [`lines`](JournalTemplatesCreateLedgerRequestBuilder::lines)
    pub fn build(self) -> Result<JournalTemplatesCreateLedgerRequest, BuildError> {
        Ok(JournalTemplatesCreateLedgerRequest {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            description: self.description,
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
        })
    }
}
