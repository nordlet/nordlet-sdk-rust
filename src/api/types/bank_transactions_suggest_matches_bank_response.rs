pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TransactionsSuggestMatchesBankResponse {
    #[serde(default)]
    pub suggestions: Vec<TransactionsSuggestMatchesBankResponseSuggestionsItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allocations: Option<Vec<TransactionsSuggestMatchesBankResponseAllocationsItem>>,
    #[serde(rename = "postingRules")]
    #[serde(default)]
    pub posting_rules: Vec<TransactionsSuggestMatchesBankResponsePostingRulesItem>,
}

impl TransactionsSuggestMatchesBankResponse {
    pub fn builder() -> TransactionsSuggestMatchesBankResponseBuilder {
        <TransactionsSuggestMatchesBankResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransactionsSuggestMatchesBankResponseBuilder {
    suggestions: Option<Vec<TransactionsSuggestMatchesBankResponseSuggestionsItem>>,
    allocations: Option<Vec<TransactionsSuggestMatchesBankResponseAllocationsItem>>,
    posting_rules: Option<Vec<TransactionsSuggestMatchesBankResponsePostingRulesItem>>,
}

impl TransactionsSuggestMatchesBankResponseBuilder {
    pub fn suggestions(
        mut self,
        value: Vec<TransactionsSuggestMatchesBankResponseSuggestionsItem>,
    ) -> Self {
        self.suggestions = Some(value);
        self
    }

    pub fn allocations(
        mut self,
        value: Vec<TransactionsSuggestMatchesBankResponseAllocationsItem>,
    ) -> Self {
        self.allocations = Some(value);
        self
    }

    pub fn posting_rules(
        mut self,
        value: Vec<TransactionsSuggestMatchesBankResponsePostingRulesItem>,
    ) -> Self {
        self.posting_rules = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TransactionsSuggestMatchesBankResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`suggestions`](TransactionsSuggestMatchesBankResponseBuilder::suggestions)
    /// - [`posting_rules`](TransactionsSuggestMatchesBankResponseBuilder::posting_rules)
    pub fn build(self) -> Result<TransactionsSuggestMatchesBankResponse, BuildError> {
        Ok(TransactionsSuggestMatchesBankResponse {
            suggestions: self
                .suggestions
                .ok_or_else(|| BuildError::missing_field("suggestions"))?,
            allocations: self.allocations,
            posting_rules: self
                .posting_rules
                .ok_or_else(|| BuildError::missing_field("posting_rules"))?,
        })
    }
}
