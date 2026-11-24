pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesProposeLinesPurchasesRequestLinesItem {
    #[serde(rename = "itemId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    #[serde(rename = "vatRatePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_rate_percent: Option<String>,
    #[serde(rename = "vatAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_amount: Option<String>,
}

impl InvoicesProposeLinesPurchasesRequestLinesItem {
    pub fn builder() -> InvoicesProposeLinesPurchasesRequestLinesItemBuilder {
        <InvoicesProposeLinesPurchasesRequestLinesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesProposeLinesPurchasesRequestLinesItemBuilder {
    item_id: Option<String>,
    vat_rate_percent: Option<String>,
    vat_amount: Option<String>,
}

impl InvoicesProposeLinesPurchasesRequestLinesItemBuilder {
    pub fn item_id(mut self, value: impl Into<String>) -> Self {
        self.item_id = Some(value.into());
        self
    }

    pub fn vat_rate_percent(mut self, value: impl Into<String>) -> Self {
        self.vat_rate_percent = Some(value.into());
        self
    }

    pub fn vat_amount(mut self, value: impl Into<String>) -> Self {
        self.vat_amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoicesProposeLinesPurchasesRequestLinesItem`].
    pub fn build(self) -> Result<InvoicesProposeLinesPurchasesRequestLinesItem, BuildError> {
        Ok(InvoicesProposeLinesPurchasesRequestLinesItem {
            item_id: self.item_id,
            vat_rate_percent: self.vat_rate_percent,
            vat_amount: self.vat_amount,
        })
    }
}
