pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DocumentsConfirmCaptureResponseOppositeInvoiceLinesItem {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "itemId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub quantity: String,
    #[serde(rename = "unitFactor")]
    #[serde(default)]
    pub unit_factor: String,
    #[serde(rename = "baseQuantity")]
    #[serde(default)]
    pub base_quantity: String,
    #[serde(rename = "unitPriceExclVat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_excl_vat: Option<String>,
    #[serde(rename = "unitPriceInclVat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price_incl_vat: Option<String>,
    #[serde(rename = "vatRatePercent")]
    #[serde(default)]
    pub vat_rate_percent: String,
    #[serde(rename = "vatClassifierCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_classifier_code: Option<String>,
    #[serde(rename = "deductiblePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deductible_percent: Option<i64>,
    #[serde(rename = "costCenterId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_center_id: Option<String>,
    #[serde(rename = "projectId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(rename = "accountCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_code: Option<String>,
    #[serde(rename = "deferralStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferral_start_date: Option<NaiveDate>,
    #[serde(rename = "deferralEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferral_end_date: Option<NaiveDate>,
    #[serde(rename = "lotNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lot_number: Option<String>,
    #[serde(rename = "expiryDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<NaiveDate>,
    #[serde(rename = "chassisNumbers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chassis_numbers: Option<Vec<String>>,
    #[serde(rename = "lineNet")]
    #[serde(default)]
    pub line_net: String,
    #[serde(rename = "lineVat")]
    #[serde(default)]
    pub line_vat: String,
    #[serde(rename = "lineGross")]
    #[serde(default)]
    pub line_gross: String,
    #[serde(rename = "sortOrder")]
    #[serde(default)]
    pub sort_order: i64,
}

impl DocumentsConfirmCaptureResponseOppositeInvoiceLinesItem {
    pub fn builder() -> DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder {
        <DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder {
    id: Option<String>,
    item_id: Option<String>,
    description: Option<String>,
    unit: Option<String>,
    quantity: Option<String>,
    unit_factor: Option<String>,
    base_quantity: Option<String>,
    unit_price_excl_vat: Option<String>,
    unit_price_incl_vat: Option<String>,
    vat_rate_percent: Option<String>,
    vat_classifier_code: Option<String>,
    deductible_percent: Option<i64>,
    cost_center_id: Option<String>,
    project_id: Option<String>,
    account_code: Option<String>,
    deferral_start_date: Option<NaiveDate>,
    deferral_end_date: Option<NaiveDate>,
    lot_number: Option<String>,
    expiry_date: Option<NaiveDate>,
    chassis_numbers: Option<Vec<String>>,
    line_net: Option<String>,
    line_vat: Option<String>,
    line_gross: Option<String>,
    sort_order: Option<i64>,
}

impl DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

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

    pub fn quantity(mut self, value: impl Into<String>) -> Self {
        self.quantity = Some(value.into());
        self
    }

    pub fn unit_factor(mut self, value: impl Into<String>) -> Self {
        self.unit_factor = Some(value.into());
        self
    }

    pub fn base_quantity(mut self, value: impl Into<String>) -> Self {
        self.base_quantity = Some(value.into());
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

    pub fn deductible_percent(mut self, value: i64) -> Self {
        self.deductible_percent = Some(value);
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

    pub fn account_code(mut self, value: impl Into<String>) -> Self {
        self.account_code = Some(value.into());
        self
    }

    pub fn deferral_start_date(mut self, value: NaiveDate) -> Self {
        self.deferral_start_date = Some(value);
        self
    }

    pub fn deferral_end_date(mut self, value: NaiveDate) -> Self {
        self.deferral_end_date = Some(value);
        self
    }

    pub fn lot_number(mut self, value: impl Into<String>) -> Self {
        self.lot_number = Some(value.into());
        self
    }

    pub fn expiry_date(mut self, value: NaiveDate) -> Self {
        self.expiry_date = Some(value);
        self
    }

    pub fn chassis_numbers(mut self, value: Vec<String>) -> Self {
        self.chassis_numbers = Some(value);
        self
    }

    pub fn line_net(mut self, value: impl Into<String>) -> Self {
        self.line_net = Some(value.into());
        self
    }

    pub fn line_vat(mut self, value: impl Into<String>) -> Self {
        self.line_vat = Some(value.into());
        self
    }

    pub fn line_gross(mut self, value: impl Into<String>) -> Self {
        self.line_gross = Some(value.into());
        self
    }

    pub fn sort_order(mut self, value: i64) -> Self {
        self.sort_order = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DocumentsConfirmCaptureResponseOppositeInvoiceLinesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::id)
    /// - [`description`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::description)
    /// - [`unit`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::unit)
    /// - [`quantity`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::quantity)
    /// - [`unit_factor`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::unit_factor)
    /// - [`base_quantity`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::base_quantity)
    /// - [`vat_rate_percent`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::vat_rate_percent)
    /// - [`line_net`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::line_net)
    /// - [`line_vat`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::line_vat)
    /// - [`line_gross`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::line_gross)
    /// - [`sort_order`](DocumentsConfirmCaptureResponseOppositeInvoiceLinesItemBuilder::sort_order)
    pub fn build(
        self,
    ) -> Result<DocumentsConfirmCaptureResponseOppositeInvoiceLinesItem, BuildError> {
        Ok(DocumentsConfirmCaptureResponseOppositeInvoiceLinesItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            item_id: self.item_id,
            description: self
                .description
                .ok_or_else(|| BuildError::missing_field("description"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
            quantity: self
                .quantity
                .ok_or_else(|| BuildError::missing_field("quantity"))?,
            unit_factor: self
                .unit_factor
                .ok_or_else(|| BuildError::missing_field("unit_factor"))?,
            base_quantity: self
                .base_quantity
                .ok_or_else(|| BuildError::missing_field("base_quantity"))?,
            unit_price_excl_vat: self.unit_price_excl_vat,
            unit_price_incl_vat: self.unit_price_incl_vat,
            vat_rate_percent: self
                .vat_rate_percent
                .ok_or_else(|| BuildError::missing_field("vat_rate_percent"))?,
            vat_classifier_code: self.vat_classifier_code,
            deductible_percent: self.deductible_percent,
            cost_center_id: self.cost_center_id,
            project_id: self.project_id,
            account_code: self.account_code,
            deferral_start_date: self.deferral_start_date,
            deferral_end_date: self.deferral_end_date,
            lot_number: self.lot_number,
            expiry_date: self.expiry_date,
            chassis_numbers: self.chassis_numbers,
            line_net: self
                .line_net
                .ok_or_else(|| BuildError::missing_field("line_net"))?,
            line_vat: self
                .line_vat
                .ok_or_else(|| BuildError::missing_field("line_vat"))?,
            line_gross: self
                .line_gross
                .ok_or_else(|| BuildError::missing_field("line_gross"))?,
            sort_order: self
                .sort_order
                .ok_or_else(|| BuildError::missing_field("sort_order"))?,
        })
    }
}
