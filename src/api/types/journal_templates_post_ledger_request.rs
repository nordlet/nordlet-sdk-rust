pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct JournalTemplatesPostLedgerRequest {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub date: NaiveDate,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub amounts: Vec<String>,
}

impl JournalTemplatesPostLedgerRequest {
    pub fn builder() -> JournalTemplatesPostLedgerRequestBuilder {
        <JournalTemplatesPostLedgerRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct JournalTemplatesPostLedgerRequestBuilder {
    id: Option<String>,
    date: Option<NaiveDate>,
    description: Option<String>,
    amounts: Option<Vec<String>>,
}

impl JournalTemplatesPostLedgerRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn date(mut self, value: NaiveDate) -> Self {
        self.date = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn amounts(mut self, value: Vec<String>) -> Self {
        self.amounts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`JournalTemplatesPostLedgerRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](JournalTemplatesPostLedgerRequestBuilder::id)
    /// - [`date`](JournalTemplatesPostLedgerRequestBuilder::date)
    /// - [`amounts`](JournalTemplatesPostLedgerRequestBuilder::amounts)
    pub fn build(self) -> Result<JournalTemplatesPostLedgerRequest, BuildError> {
        Ok(JournalTemplatesPostLedgerRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
            description: self.description,
            amounts: self
                .amounts
                .ok_or_else(|| BuildError::missing_field("amounts"))?,
        })
    }
}
