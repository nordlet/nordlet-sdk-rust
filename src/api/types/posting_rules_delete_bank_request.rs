pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostingRulesDeleteBankRequest {
    #[serde(default)]
    pub id: String,
}

impl PostingRulesDeleteBankRequest {
    pub fn builder() -> PostingRulesDeleteBankRequestBuilder {
        <PostingRulesDeleteBankRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostingRulesDeleteBankRequestBuilder {
    id: Option<String>,
}

impl PostingRulesDeleteBankRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PostingRulesDeleteBankRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PostingRulesDeleteBankRequestBuilder::id)
    pub fn build(self) -> Result<PostingRulesDeleteBankRequest, BuildError> {
        Ok(PostingRulesDeleteBankRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
