pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostingRulesDeleteBankResponse {
    #[serde(default)]
    pub id: String,
}

impl PostingRulesDeleteBankResponse {
    pub fn builder() -> PostingRulesDeleteBankResponseBuilder {
        <PostingRulesDeleteBankResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostingRulesDeleteBankResponseBuilder {
    id: Option<String>,
}

impl PostingRulesDeleteBankResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PostingRulesDeleteBankResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PostingRulesDeleteBankResponseBuilder::id)
    pub fn build(self) -> Result<PostingRulesDeleteBankResponse, BuildError> {
        Ok(PostingRulesDeleteBankResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
