pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct JournalTemplatesDeleteLedgerRequest {
    #[serde(default)]
    pub id: String,
}

impl JournalTemplatesDeleteLedgerRequest {
    pub fn builder() -> JournalTemplatesDeleteLedgerRequestBuilder {
        <JournalTemplatesDeleteLedgerRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct JournalTemplatesDeleteLedgerRequestBuilder {
    id: Option<String>,
}

impl JournalTemplatesDeleteLedgerRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`JournalTemplatesDeleteLedgerRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](JournalTemplatesDeleteLedgerRequestBuilder::id)
    pub fn build(self) -> Result<JournalTemplatesDeleteLedgerRequest, BuildError> {
        Ok(JournalTemplatesDeleteLedgerRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
