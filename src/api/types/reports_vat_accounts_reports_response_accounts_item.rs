pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct VatAccountsReportsResponseAccountsItem {
    #[serde(rename = "accountCode")]
    #[serde(default)]
    pub account_code: String,
    #[serde(default)]
    pub rules: Vec<VatAccountsReportsResponseAccountsItemRulesItem>,
    pub side: VatAccountsReportsResponseAccountsItemSide,
    #[serde(default)]
    pub posted: String,
    #[serde(default)]
    pub expected: String,
    #[serde(default)]
    pub difference: String,
    #[serde(default)]
    pub settlements: String,
    #[serde(rename = "byDocumentType")]
    #[serde(default)]
    pub by_document_type: Vec<VatAccountsReportsResponseAccountsItemByDocumentTypeItem>,
}

impl VatAccountsReportsResponseAccountsItem {
    pub fn builder() -> VatAccountsReportsResponseAccountsItemBuilder {
        <VatAccountsReportsResponseAccountsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VatAccountsReportsResponseAccountsItemBuilder {
    account_code: Option<String>,
    rules: Option<Vec<VatAccountsReportsResponseAccountsItemRulesItem>>,
    side: Option<VatAccountsReportsResponseAccountsItemSide>,
    posted: Option<String>,
    expected: Option<String>,
    difference: Option<String>,
    settlements: Option<String>,
    by_document_type: Option<Vec<VatAccountsReportsResponseAccountsItemByDocumentTypeItem>>,
}

impl VatAccountsReportsResponseAccountsItemBuilder {
    pub fn account_code(mut self, value: impl Into<String>) -> Self {
        self.account_code = Some(value.into());
        self
    }

    pub fn rules(mut self, value: Vec<VatAccountsReportsResponseAccountsItemRulesItem>) -> Self {
        self.rules = Some(value);
        self
    }

    pub fn side(mut self, value: VatAccountsReportsResponseAccountsItemSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn posted(mut self, value: impl Into<String>) -> Self {
        self.posted = Some(value.into());
        self
    }

    pub fn expected(mut self, value: impl Into<String>) -> Self {
        self.expected = Some(value.into());
        self
    }

    pub fn difference(mut self, value: impl Into<String>) -> Self {
        self.difference = Some(value.into());
        self
    }

    pub fn settlements(mut self, value: impl Into<String>) -> Self {
        self.settlements = Some(value.into());
        self
    }

    pub fn by_document_type(
        mut self,
        value: Vec<VatAccountsReportsResponseAccountsItemByDocumentTypeItem>,
    ) -> Self {
        self.by_document_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`VatAccountsReportsResponseAccountsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_code`](VatAccountsReportsResponseAccountsItemBuilder::account_code)
    /// - [`rules`](VatAccountsReportsResponseAccountsItemBuilder::rules)
    /// - [`side`](VatAccountsReportsResponseAccountsItemBuilder::side)
    /// - [`posted`](VatAccountsReportsResponseAccountsItemBuilder::posted)
    /// - [`expected`](VatAccountsReportsResponseAccountsItemBuilder::expected)
    /// - [`difference`](VatAccountsReportsResponseAccountsItemBuilder::difference)
    /// - [`settlements`](VatAccountsReportsResponseAccountsItemBuilder::settlements)
    /// - [`by_document_type`](VatAccountsReportsResponseAccountsItemBuilder::by_document_type)
    pub fn build(self) -> Result<VatAccountsReportsResponseAccountsItem, BuildError> {
        Ok(VatAccountsReportsResponseAccountsItem {
            account_code: self
                .account_code
                .ok_or_else(|| BuildError::missing_field("account_code"))?,
            rules: self
                .rules
                .ok_or_else(|| BuildError::missing_field("rules"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            posted: self
                .posted
                .ok_or_else(|| BuildError::missing_field("posted"))?,
            expected: self
                .expected
                .ok_or_else(|| BuildError::missing_field("expected"))?,
            difference: self
                .difference
                .ok_or_else(|| BuildError::missing_field("difference"))?,
            settlements: self
                .settlements
                .ok_or_else(|| BuildError::missing_field("settlements"))?,
            by_document_type: self
                .by_document_type
                .ok_or_else(|| BuildError::missing_field("by_document_type"))?,
        })
    }
}
