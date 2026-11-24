pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct JournalTemplatesListLedgerResponseRowsItemLinesItem {
    #[serde(rename = "accountCode")]
    #[serde(default)]
    pub account_code: String,
    pub side: JournalTemplatesListLedgerResponseRowsItemLinesItemSide,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "costCenterId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_center_id: Option<String>,
    #[serde(rename = "projectId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(rename = "partnerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partner_id: Option<String>,
}

impl JournalTemplatesListLedgerResponseRowsItemLinesItem {
    pub fn builder() -> JournalTemplatesListLedgerResponseRowsItemLinesItemBuilder {
        <JournalTemplatesListLedgerResponseRowsItemLinesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct JournalTemplatesListLedgerResponseRowsItemLinesItemBuilder {
    account_code: Option<String>,
    side: Option<JournalTemplatesListLedgerResponseRowsItemLinesItemSide>,
    description: Option<String>,
    cost_center_id: Option<String>,
    project_id: Option<String>,
    partner_id: Option<String>,
}

impl JournalTemplatesListLedgerResponseRowsItemLinesItemBuilder {
    pub fn account_code(mut self, value: impl Into<String>) -> Self {
        self.account_code = Some(value.into());
        self
    }

    pub fn side(mut self, value: JournalTemplatesListLedgerResponseRowsItemLinesItemSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn cost_center_id(mut self, value: impl Into<String>) -> Self {
        self.cost_center_id = Some(value.into());
        self
    }

    pub fn project_id(mut self, value: impl Into<String>) -> Self {
        self.project_id = Some(value.into());
        self
    }

    pub fn partner_id(mut self, value: impl Into<String>) -> Self {
        self.partner_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`JournalTemplatesListLedgerResponseRowsItemLinesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_code`](JournalTemplatesListLedgerResponseRowsItemLinesItemBuilder::account_code)
    /// - [`side`](JournalTemplatesListLedgerResponseRowsItemLinesItemBuilder::side)
    pub fn build(self) -> Result<JournalTemplatesListLedgerResponseRowsItemLinesItem, BuildError> {
        Ok(JournalTemplatesListLedgerResponseRowsItemLinesItem {
            account_code: self
                .account_code
                .ok_or_else(|| BuildError::missing_field("account_code"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            description: self.description,
            cost_center_id: self.cost_center_id,
            project_id: self.project_id,
            partner_id: self.partner_id,
        })
    }
}
