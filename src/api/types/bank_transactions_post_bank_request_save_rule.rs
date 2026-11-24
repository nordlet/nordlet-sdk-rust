pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TransactionsPostBankRequestSaveRule {
    #[serde(rename = "counterpartyContains")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterparty_contains: Option<String>,
    #[serde(rename = "descriptionContains")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_contains: Option<String>,
}

impl TransactionsPostBankRequestSaveRule {
    pub fn builder() -> TransactionsPostBankRequestSaveRuleBuilder {
        <TransactionsPostBankRequestSaveRuleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransactionsPostBankRequestSaveRuleBuilder {
    counterparty_contains: Option<String>,
    description_contains: Option<String>,
}

impl TransactionsPostBankRequestSaveRuleBuilder {
    pub fn counterparty_contains(mut self, value: impl Into<String>) -> Self {
        self.counterparty_contains = Some(value.into());
        self
    }

    pub fn description_contains(mut self, value: impl Into<String>) -> Self {
        self.description_contains = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TransactionsPostBankRequestSaveRule`].
    pub fn build(self) -> Result<TransactionsPostBankRequestSaveRule, BuildError> {
        Ok(TransactionsPostBankRequestSaveRule {
            counterparty_contains: self.counterparty_contains,
            description_contains: self.description_contains,
        })
    }
}
