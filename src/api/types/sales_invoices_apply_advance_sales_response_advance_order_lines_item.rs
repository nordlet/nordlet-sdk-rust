pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItem {
    #[serde(default)]
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
    #[serde(rename = "unitPriceExclVat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_excl_vat: Option<String>,
    #[serde(rename = "netAmount")]
    #[serde(default)]
    pub net_amount: String,
    #[serde(rename = "vatAmount")]
    #[serde(default)]
    pub vat_amount: String,
    #[serde(rename = "vatClassifierCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_classifier_code: Option<String>,
    #[serde(rename = "vatRatePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_rate_percent: Option<String>,
}

impl InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItem {
    pub fn builder() -> InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItemBuilder {
        <InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItemBuilder {
    description: Option<String>,
    unit: Option<String>,
    quantity: Option<String>,
    unit_price_excl_vat: Option<String>,
    net_amount: Option<String>,
    vat_amount: Option<String>,
    vat_classifier_code: Option<String>,
    vat_rate_percent: Option<String>,
}

impl InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItemBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn unit(mut self, value: impl Into<String>) -> Self {
        self.unit = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: impl Into<String>) -> Self {
        self.quantity = Some(value.into());
        self
    }

    pub fn unit_price_excl_vat(mut self, value: impl Into<String>) -> Self {
        self.unit_price_excl_vat = Some(value.into());
        self
    }

    pub fn net_amount(mut self, value: impl Into<String>) -> Self {
        self.net_amount = Some(value.into());
        self
    }

    pub fn vat_amount(mut self, value: impl Into<String>) -> Self {
        self.vat_amount = Some(value.into());
        self
    }

    pub fn vat_classifier_code(mut self, value: impl Into<String>) -> Self {
        self.vat_classifier_code = Some(value.into());
        self
    }

    pub fn vat_rate_percent(mut self, value: impl Into<String>) -> Self {
        self.vat_rate_percent = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`description`](InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItemBuilder::description)
    /// - [`net_amount`](InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItemBuilder::net_amount)
    /// - [`vat_amount`](InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItemBuilder::vat_amount)
    pub fn build(
        self,
    ) -> Result<InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItem, BuildError> {
        Ok(InvoicesApplyAdvanceSalesResponseAdvanceOrderLinesItem {
            description: self
                .description
                .ok_or_else(|| BuildError::missing_field("description"))?,
            unit: self.unit,
            quantity: self.quantity,
            unit_price_excl_vat: self.unit_price_excl_vat,
            net_amount: self
                .net_amount
                .ok_or_else(|| BuildError::missing_field("net_amount"))?,
            vat_amount: self
                .vat_amount
                .ok_or_else(|| BuildError::missing_field("vat_amount"))?,
            vat_classifier_code: self.vat_classifier_code,
            vat_rate_percent: self.vat_rate_percent,
        })
    }
}
