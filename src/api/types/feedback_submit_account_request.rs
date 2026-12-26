pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FeedbackSubmitAccountRequest {
    #[serde(default)]
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<FeedbackSubmitAccountRequestCategory>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<FeedbackSubmitAccountRequestSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
}

impl FeedbackSubmitAccountRequest {
    pub fn builder() -> FeedbackSubmitAccountRequestBuilder {
        <FeedbackSubmitAccountRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FeedbackSubmitAccountRequestBuilder {
    message: Option<String>,
    category: Option<FeedbackSubmitAccountRequestCategory>,
    source: Option<FeedbackSubmitAccountRequestSource>,
    operation: Option<String>,
}

impl FeedbackSubmitAccountRequestBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn category(mut self, value: FeedbackSubmitAccountRequestCategory) -> Self {
        self.category = Some(value);
        self
    }

    pub fn source(mut self, value: FeedbackSubmitAccountRequestSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn operation(mut self, value: impl Into<String>) -> Self {
        self.operation = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FeedbackSubmitAccountRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](FeedbackSubmitAccountRequestBuilder::message)
    pub fn build(self) -> Result<FeedbackSubmitAccountRequest, BuildError> {
        Ok(FeedbackSubmitAccountRequest {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            category: self.category,
            source: self.source,
            operation: self.operation,
        })
    }
}
