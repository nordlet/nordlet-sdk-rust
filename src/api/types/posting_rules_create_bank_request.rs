pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostingRulesCreateBankRequest {
    #[serde(rename = "counterpartyContains")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterparty_contains: Option<String>,
    #[serde(rename = "descriptionContains")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_contains: Option<String>,
    #[serde(rename = "accountCode")]
    #[serde(default)]
    pub account_code: String,
    #[serde(rename = "partnerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partner_id: Option<String>,
}

impl PostingRulesCreateBankRequest {
    pub fn builder() -> PostingRulesCreateBankRequestBuilder {
        <PostingRulesCreateBankRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostingRulesCreateBankRequestBuilder {
    counterparty_contains: Option<String>,
    description_contains: Option<String>,
    account_code: Option<String>,
    partner_id: Option<String>,
}

impl PostingRulesCreateBankRequestBuilder {
    pub fn counterparty_contains(mut self, value: impl Into<String>) -> Self {
        self.counterparty_contains = Some(value.into());
        self
    }

    pub fn description_contains(mut self, value: impl Into<String>) -> Self {
        self.description_contains = Some(value.into());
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

    /// Consumes the builder and constructs a [`PostingRulesCreateBankRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_code`](PostingRulesCreateBankRequestBuilder::account_code)
    pub fn build(self) -> Result<PostingRulesCreateBankRequest, BuildError> {
        Ok(PostingRulesCreateBankRequest {
            counterparty_contains: self.counterparty_contains,
            description_contains: self.description_contains,
            account_code: self
                .account_code
                .ok_or_else(|| BuildError::missing_field("account_code"))?,
            partner_id: self.partner_id,
        })
    }
}
