pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PlKsefReceivedSyncDeclarationsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub from: Option<DateTime<FixedOffset>>,
}

impl PlKsefReceivedSyncDeclarationsRequest {
    pub fn builder() -> PlKsefReceivedSyncDeclarationsRequestBuilder {
        <PlKsefReceivedSyncDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlKsefReceivedSyncDeclarationsRequestBuilder {
    from: Option<DateTime<FixedOffset>>,
}

impl PlKsefReceivedSyncDeclarationsRequestBuilder {
    pub fn from(mut self, value: DateTime<FixedOffset>) -> Self {
        self.from = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PlKsefReceivedSyncDeclarationsRequest`].
    pub fn build(self) -> Result<PlKsefReceivedSyncDeclarationsRequest, BuildError> {
        Ok(PlKsefReceivedSyncDeclarationsRequest { from: self.from })
    }
}
