pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostingRulesListBankResponseRowsItem {
    #[serde(default)]
    pub id: String,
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
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
}

impl PostingRulesListBankResponseRowsItem {
    pub fn builder() -> PostingRulesListBankResponseRowsItemBuilder {
        <PostingRulesListBankResponseRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostingRulesListBankResponseRowsItemBuilder {
    id: Option<String>,
    counterparty_contains: Option<String>,
    description_contains: Option<String>,
    account_code: Option<String>,
    partner_id: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
}

impl PostingRulesListBankResponseRowsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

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

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostingRulesListBankResponseRowsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PostingRulesListBankResponseRowsItemBuilder::id)
    /// - [`account_code`](PostingRulesListBankResponseRowsItemBuilder::account_code)
    /// - [`created_at`](PostingRulesListBankResponseRowsItemBuilder::created_at)
    pub fn build(self) -> Result<PostingRulesListBankResponseRowsItem, BuildError> {
        Ok(PostingRulesListBankResponseRowsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            counterparty_contains: self.counterparty_contains,
            description_contains: self.description_contains,
            account_code: self
                .account_code
                .ok_or_else(|| BuildError::missing_field("account_code"))?,
            partner_id: self.partner_id,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
        })
    }
}
