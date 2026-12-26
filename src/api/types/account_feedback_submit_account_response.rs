pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FeedbackSubmitAccountResponse {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub received: bool,
}

impl FeedbackSubmitAccountResponse {
    pub fn builder() -> FeedbackSubmitAccountResponseBuilder {
        <FeedbackSubmitAccountResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FeedbackSubmitAccountResponseBuilder {
    id: Option<String>,
    received: Option<bool>,
}

impl FeedbackSubmitAccountResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn received(mut self, value: bool) -> Self {
        self.received = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FeedbackSubmitAccountResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](FeedbackSubmitAccountResponseBuilder::id)
    /// - [`received`](FeedbackSubmitAccountResponseBuilder::received)
    pub fn build(self) -> Result<FeedbackSubmitAccountResponse, BuildError> {
        Ok(FeedbackSubmitAccountResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            received: self
                .received
                .ok_or_else(|| BuildError::missing_field("received"))?,
        })
    }
}
