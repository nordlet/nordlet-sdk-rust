pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PlKsefReceivedSyncDeclarationsResponse {
    pub state: PlKsefReceivedSyncDeclarationsResponseState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default)]
    pub stored: i64,
    #[serde(default)]
    pub linked: i64,
    #[serde(default)]
    pub skipped: i64,
}

impl PlKsefReceivedSyncDeclarationsResponse {
    pub fn builder() -> PlKsefReceivedSyncDeclarationsResponseBuilder {
        <PlKsefReceivedSyncDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlKsefReceivedSyncDeclarationsResponseBuilder {
    state: Option<PlKsefReceivedSyncDeclarationsResponseState>,
    from: Option<String>,
    stored: Option<i64>,
    linked: Option<i64>,
    skipped: Option<i64>,
}

impl PlKsefReceivedSyncDeclarationsResponseBuilder {
    pub fn state(mut self, value: PlKsefReceivedSyncDeclarationsResponseState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn stored(mut self, value: i64) -> Self {
        self.stored = Some(value);
        self
    }

    pub fn linked(mut self, value: i64) -> Self {
        self.linked = Some(value);
        self
    }

    pub fn skipped(mut self, value: i64) -> Self {
        self.skipped = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PlKsefReceivedSyncDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`state`](PlKsefReceivedSyncDeclarationsResponseBuilder::state)
    /// - [`stored`](PlKsefReceivedSyncDeclarationsResponseBuilder::stored)
    /// - [`linked`](PlKsefReceivedSyncDeclarationsResponseBuilder::linked)
    /// - [`skipped`](PlKsefReceivedSyncDeclarationsResponseBuilder::skipped)
    pub fn build(self) -> Result<PlKsefReceivedSyncDeclarationsResponse, BuildError> {
        Ok(PlKsefReceivedSyncDeclarationsResponse {
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
            from: self.from,
            stored: self
                .stored
                .ok_or_else(|| BuildError::missing_field("stored"))?,
            linked: self
                .linked
                .ok_or_else(|| BuildError::missing_field("linked"))?,
            skipped: self
                .skipped
                .ok_or_else(|| BuildError::missing_field("skipped"))?,
        })
    }
}
