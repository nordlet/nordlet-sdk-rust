pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct JournalTemplatesDeleteLedgerResponse {
    #[serde(default)]
    pub deleted: bool,
}

impl JournalTemplatesDeleteLedgerResponse {
    pub fn builder() -> JournalTemplatesDeleteLedgerResponseBuilder {
        <JournalTemplatesDeleteLedgerResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct JournalTemplatesDeleteLedgerResponseBuilder {
    deleted: Option<bool>,
}

impl JournalTemplatesDeleteLedgerResponseBuilder {
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`JournalTemplatesDeleteLedgerResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted`](JournalTemplatesDeleteLedgerResponseBuilder::deleted)
    pub fn build(self) -> Result<JournalTemplatesDeleteLedgerResponse, BuildError> {
        Ok(JournalTemplatesDeleteLedgerResponse {
            deleted: self
                .deleted
                .ok_or_else(|| BuildError::missing_field("deleted"))?,
        })
    }
}
