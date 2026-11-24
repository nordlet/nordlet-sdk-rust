pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostingRulesListBankResponse {
    #[serde(default)]
    pub rows: Vec<PostingRulesListBankResponseRowsItem>,
}

impl PostingRulesListBankResponse {
    pub fn builder() -> PostingRulesListBankResponseBuilder {
        <PostingRulesListBankResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostingRulesListBankResponseBuilder {
    rows: Option<Vec<PostingRulesListBankResponseRowsItem>>,
}

impl PostingRulesListBankResponseBuilder {
    pub fn rows(mut self, value: Vec<PostingRulesListBankResponseRowsItem>) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostingRulesListBankResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rows`](PostingRulesListBankResponseBuilder::rows)
    pub fn build(self) -> Result<PostingRulesListBankResponse, BuildError> {
        Ok(PostingRulesListBankResponse {
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
