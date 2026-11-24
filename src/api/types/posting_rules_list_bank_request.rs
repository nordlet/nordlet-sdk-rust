pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostingRulesListBankRequest {}

impl PostingRulesListBankRequest {
    pub fn builder() -> PostingRulesListBankRequestBuilder {
        <PostingRulesListBankRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostingRulesListBankRequestBuilder {}

impl PostingRulesListBankRequestBuilder {
    /// Consumes the builder and constructs a [`PostingRulesListBankRequest`].
    pub fn build(self) -> Result<PostingRulesListBankRequest, BuildError> {
        Ok(PostingRulesListBankRequest {})
    }
}
