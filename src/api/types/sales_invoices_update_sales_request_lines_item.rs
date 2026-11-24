pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InvoicesUpdateSalesRequestLinesItem {
    #[serde(rename = "itemId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<InvoicesUpdateSalesRequestLinesItemQuantity>,
    #[serde(rename = "unitPriceExclVat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_excl_vat: Option<String>,
    #[serde(rename = "unitPriceInclVat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_incl_vat: Option<String>,
    #[serde(rename = "vatRatePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_rate_percent: Option<String>,
    #[serde(rename = "vatClassifierCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_classifier_code: Option<String>,
    #[serde(rename = "costCenterId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_center_id: Option<String>,
    #[serde(rename = "projectId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recognition: Option<InvoicesUpdateSalesRequestLinesItemRecognition>,
    /// A fixed asset sold on this line: the line net is booked to the assets.disposalProceeds posting rule account and `assets/assets/dispose` takes the proceeds from the issued invoice. Only on an invoice (422), only for an asset that is not disposed, and not with revenue recognition over time.
    #[serde(rename = "assetId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    #[serde(rename = "vatExemptionBasis")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_exemption_basis: Option<String>,
    /// The revenue account the line is credited to at issue, a postable account of the company's chart (422 otherwise); without it the operation type's income account, else the item's sale account, else the services revenue posting rule account for a service item or a line without an item and the products revenue posting rule account for a product item. A line that sells a fixed asset always goes to `assets.disposalProceeds`.
    #[serde(rename = "accountCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_code: Option<String>,
    #[serde(rename = "standaloneSellingPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub standalone_selling_price: Option<String>,
    #[serde(rename = "refundEstimatePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_estimate_percent: Option<String>,
}

impl InvoicesUpdateSalesRequestLinesItem {
    pub fn builder() -> InvoicesUpdateSalesRequestLinesItemBuilder {
        <InvoicesUpdateSalesRequestLinesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesUpdateSalesRequestLinesItemBuilder {
    item_id: Option<String>,
    description: Option<String>,
    unit: Option<String>,
    quantity: Option<InvoicesUpdateSalesRequestLinesItemQuantity>,
    unit_price_excl_vat: Option<String>,
    unit_price_incl_vat: Option<String>,
    vat_rate_percent: Option<String>,
    vat_classifier_code: Option<String>,
    cost_center_id: Option<String>,
    project_id: Option<String>,
    recognition: Option<InvoicesUpdateSalesRequestLinesItemRecognition>,
    asset_id: Option<String>,
    vat_exemption_basis: Option<String>,
    account_code: Option<String>,
    standalone_selling_price: Option<String>,
    refund_estimate_percent: Option<String>,
}

impl InvoicesUpdateSalesRequestLinesItemBuilder {
    pub fn item_id(mut self, value: impl Into<String>) -> Self {
        self.item_id = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn unit(mut self, value: impl Into<String>) -> Self {
        self.unit = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: InvoicesUpdateSalesRequestLinesItemQuantity) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn unit_price_excl_vat(mut self, value: impl Into<String>) -> Self {
        self.unit_price_excl_vat = Some(value.into());
        self
    }

    pub fn unit_price_incl_vat(mut self, value: impl Into<String>) -> Self {
        self.unit_price_incl_vat = Some(value.into());
        self
    }

    pub fn vat_rate_percent(mut self, value: impl Into<String>) -> Self {
        self.vat_rate_percent = Some(value.into());
        self
    }

    pub fn vat_classifier_code(mut self, value: impl Into<String>) -> Self {
        self.vat_classifier_code = Some(value.into());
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

    pub fn recognition(mut self, value: InvoicesUpdateSalesRequestLinesItemRecognition) -> Self {
        self.recognition = Some(value);
        self
    }

    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn vat_exemption_basis(mut self, value: impl Into<String>) -> Self {
        self.vat_exemption_basis = Some(value.into());
        self
    }

    pub fn account_code(mut self, value: impl Into<String>) -> Self {
        self.account_code = Some(value.into());
        self
    }

    pub fn standalone_selling_price(mut self, value: impl Into<String>) -> Self {
        self.standalone_selling_price = Some(value.into());
        self
    }

    pub fn refund_estimate_percent(mut self, value: impl Into<String>) -> Self {
        self.refund_estimate_percent = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoicesUpdateSalesRequestLinesItem`].
    pub fn build(self) -> Result<InvoicesUpdateSalesRequestLinesItem, BuildError> {
        Ok(InvoicesUpdateSalesRequestLinesItem {
            item_id: self.item_id,
            description: self.description,
            unit: self.unit,
            quantity: self.quantity,
            unit_price_excl_vat: self.unit_price_excl_vat,
            unit_price_incl_vat: self.unit_price_incl_vat,
            vat_rate_percent: self.vat_rate_percent,
            vat_classifier_code: self.vat_classifier_code,
            cost_center_id: self.cost_center_id,
            project_id: self.project_id,
            recognition: self.recognition,
            asset_id: self.asset_id,
            vat_exemption_basis: self.vat_exemption_basis,
            account_code: self.account_code,
            standalone_selling_price: self.standalone_selling_price,
            refund_estimate_percent: self.refund_estimate_percent,
        })
    }
}
