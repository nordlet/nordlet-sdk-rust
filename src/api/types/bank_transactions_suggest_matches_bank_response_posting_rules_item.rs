pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TransactionsSuggestMatchesBankResponsePostingRulesItem {
    #[serde(rename = "ruleId")]
    #[serde(default)]
    pub rule_id: String,
    #[serde(rename = "accountCode")]
    #[serde(default)]
    pub account_code: String,
    #[serde(rename = "partnerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partner_id: Option<String>,
}

impl TransactionsSuggestMatchesBankResponsePostingRulesItem {
    pub fn builder() -> TransactionsSuggestMatchesBankResponsePostingRulesItemBuilder {
        <TransactionsSuggestMatchesBankResponsePostingRulesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransactionsSuggestMatchesBankResponsePostingRulesItemBuilder {
    rule_id: Option<String>,
    account_code: Option<String>,
    partner_id: Option<String>,
}

impl TransactionsSuggestMatchesBankResponsePostingRulesItemBuilder {
    pub fn rule_id(mut self, value: impl Into<String>) -> Self {
        self.rule_id = Some(value.into());
        self
    }

    pub fn account_code(mut self, value: impl Into<String>) -> Self {
        self.account_code = Some(value.into());
        self
    }

    pub fn partner_id(mut self, value: impl Into<String>) -> Self {
        self.partner_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TransactionsSuggestMatchesBankResponsePostingRulesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rule_id`](TransactionsSuggestMatchesBankResponsePostingRulesItemBuilder::rule_id)
    /// - [`account_code`](TransactionsSuggestMatchesBankResponsePostingRulesItemBuilder::account_code)
    pub fn build(
        self,
    ) -> Result<TransactionsSuggestMatchesBankResponsePostingRulesItem, BuildError> {
        Ok(TransactionsSuggestMatchesBankResponsePostingRulesItem {
            rule_id: self
                .rule_id
                .ok_or_else(|| BuildError::missing_field("rule_id"))?,
            account_code: self
                .account_code
                .ok_or_else(|| BuildError::missing_field("account_code"))?,
            partner_id: self.partner_id,
        })
    }
}
