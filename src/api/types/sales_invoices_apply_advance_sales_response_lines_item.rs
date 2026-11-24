pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct InvoicesApplyAdvanceSalesResponseLinesItem {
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
    #[serde(rename = "vatExemptionBasis")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_exemption_basis: Option<String>,
    #[serde(rename = "accountCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_code: Option<String>,
    #[serde(rename = "assetId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    #[serde(rename = "costCenterId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_center_id: Option<String>,
    #[serde(rename = "projectId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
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
    #[serde(rename = "recognitionMethod")]
    pub recognition_method: InvoicesApplyAdvanceSalesResponseLinesItemRecognitionMethod,
    #[serde(rename = "recognitionStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recognition_start_date: Option<NaiveDate>,
    #[serde(rename = "recognitionEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recognition_end_date: Option<NaiveDate>,
    #[serde(rename = "recognitionMilestones")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recognition_milestones:
        Option<Vec<InvoicesApplyAdvanceSalesResponseLinesItemRecognitionMilestonesItem>>,
    #[serde(rename = "standaloneSellingPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub standalone_selling_price: Option<String>,
    #[serde(rename = "allocatedNet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allocated_net: Option<String>,
    #[serde(rename = "refundEstimatePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_estimate_percent: Option<String>,
}

impl InvoicesApplyAdvanceSalesResponseLinesItem {
    pub fn builder() -> InvoicesApplyAdvanceSalesResponseLinesItemBuilder {
        <InvoicesApplyAdvanceSalesResponseLinesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesApplyAdvanceSalesResponseLinesItemBuilder {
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
    vat_exemption_basis: Option<String>,
    account_code: Option<String>,
    asset_id: Option<String>,
    cost_center_id: Option<String>,
    project_id: Option<String>,
    line_net: Option<String>,
    line_vat: Option<String>,
    line_gross: Option<String>,
    sort_order: Option<i64>,
    recognition_method: Option<InvoicesApplyAdvanceSalesResponseLinesItemRecognitionMethod>,
    recognition_start_date: Option<NaiveDate>,
    recognition_end_date: Option<NaiveDate>,
    recognition_milestones:
        Option<Vec<InvoicesApplyAdvanceSalesResponseLinesItemRecognitionMilestonesItem>>,
    standalone_selling_price: Option<String>,
    allocated_net: Option<String>,
    refund_estimate_percent: Option<String>,
}

impl InvoicesApplyAdvanceSalesResponseLinesItemBuilder {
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

    pub fn vat_exemption_basis(mut self, value: impl Into<String>) -> Self {
        self.vat_exemption_basis = Some(value.into());
        self
    }

    pub fn account_code(mut self, value: impl Into<String>) -> Self {
        self.account_code = Some(value.into());
        self
    }

    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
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

    pub fn recognition_method(
        mut self,
        value: InvoicesApplyAdvanceSalesResponseLinesItemRecognitionMethod,
    ) -> Self {
        self.recognition_method = Some(value);
        self
    }

    pub fn recognition_start_date(mut self, value: NaiveDate) -> Self {
        self.recognition_start_date = Some(value);
        self
    }

    pub fn recognition_end_date(mut self, value: NaiveDate) -> Self {
        self.recognition_end_date = Some(value);
        self
    }

    pub fn recognition_milestones(
        mut self,
        value: Vec<InvoicesApplyAdvanceSalesResponseLinesItemRecognitionMilestonesItem>,
    ) -> Self {
        self.recognition_milestones = Some(value);
        self
    }

    pub fn standalone_selling_price(mut self, value: impl Into<String>) -> Self {
        self.standalone_selling_price = Some(value.into());
        self
    }

    pub fn allocated_net(mut self, value: impl Into<String>) -> Self {
        self.allocated_net = Some(value.into());
        self
    }

    pub fn refund_estimate_percent(mut self, value: impl Into<String>) -> Self {
        self.refund_estimate_percent = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoicesApplyAdvanceSalesResponseLinesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::id)
    /// - [`description`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::description)
    /// - [`unit`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::unit)
    /// - [`quantity`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::quantity)
    /// - [`unit_factor`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::unit_factor)
    /// - [`base_quantity`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::base_quantity)
    /// - [`vat_rate_percent`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::vat_rate_percent)
    /// - [`line_net`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::line_net)
    /// - [`line_vat`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::line_vat)
    /// - [`line_gross`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::line_gross)
    /// - [`sort_order`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::sort_order)
    /// - [`recognition_method`](InvoicesApplyAdvanceSalesResponseLinesItemBuilder::recognition_method)
    pub fn build(self) -> Result<InvoicesApplyAdvanceSalesResponseLinesItem, BuildError> {
        Ok(InvoicesApplyAdvanceSalesResponseLinesItem {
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
            vat_exemption_basis: self.vat_exemption_basis,
            account_code: self.account_code,
            asset_id: self.asset_id,
            cost_center_id: self.cost_center_id,
            project_id: self.project_id,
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
            recognition_method: self
                .recognition_method
                .ok_or_else(|| BuildError::missing_field("recognition_method"))?,
            recognition_start_date: self.recognition_start_date,
            recognition_end_date: self.recognition_end_date,
            recognition_milestones: self.recognition_milestones,
            standalone_selling_price: self.standalone_selling_price,
            allocated_net: self.allocated_net,
            refund_estimate_percent: self.refund_estimate_percent,
        })
    }
}
