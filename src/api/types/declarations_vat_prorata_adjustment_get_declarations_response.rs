pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VatProrataAdjustmentGetDeclarationsResponse {
    #[serde(rename = "fiscalYear")]
    #[serde(default)]
    pub fiscal_year: i64,
    #[serde(rename = "provisionalPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provisional_percent: Option<String>,
    #[serde(rename = "computedPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub computed_percent: Option<String>,
    #[serde(rename = "definitivePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definitive_percent: Option<String>,
    #[serde(rename = "turnoverWithDeduction")]
    #[serde(default)]
    pub turnover_with_deduction: String,
    #[serde(rename = "turnoverWithoutDeduction")]
    #[serde(default)]
    pub turnover_without_deduction: String,
    #[serde(rename = "capitalGoodsSales")]
    #[serde(default)]
    pub capital_goods_sales: String,
    #[serde(rename = "proRataVat")]
    #[serde(default)]
    pub pro_rata_vat: String,
    #[serde(rename = "deductedVat")]
    #[serde(default)]
    pub deducted_vat: String,
    #[serde(rename = "definitiveDeductibleVat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definitive_deductible_vat: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adjustment: Option<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub source: String,
}

impl VatProrataAdjustmentGetDeclarationsResponse {
    pub fn builder() -> VatProrataAdjustmentGetDeclarationsResponseBuilder {
        <VatProrataAdjustmentGetDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VatProrataAdjustmentGetDeclarationsResponseBuilder {
    fiscal_year: Option<i64>,
    provisional_percent: Option<String>,
    computed_percent: Option<String>,
    definitive_percent: Option<String>,
    turnover_with_deduction: Option<String>,
    turnover_without_deduction: Option<String>,
    capital_goods_sales: Option<String>,
    pro_rata_vat: Option<String>,
    deducted_vat: Option<String>,
    definitive_deductible_vat: Option<String>,
    adjustment: Option<String>,
    warnings: Option<Vec<String>>,
    source: Option<String>,
}

impl VatProrataAdjustmentGetDeclarationsResponseBuilder {
    pub fn fiscal_year(mut self, value: i64) -> Self {
        self.fiscal_year = Some(value);
        self
    }

    pub fn provisional_percent(mut self, value: impl Into<String>) -> Self {
        self.provisional_percent = Some(value.into());
        self
    }

    pub fn computed_percent(mut self, value: impl Into<String>) -> Self {
        self.computed_percent = Some(value.into());
        self
    }

    pub fn definitive_percent(mut self, value: impl Into<String>) -> Self {
        self.definitive_percent = Some(value.into());
        self
    }

    pub fn turnover_with_deduction(mut self, value: impl Into<String>) -> Self {
        self.turnover_with_deduction = Some(value.into());
        self
    }

    pub fn turnover_without_deduction(mut self, value: impl Into<String>) -> Self {
        self.turnover_without_deduction = Some(value.into());
        self
    }

    pub fn capital_goods_sales(mut self, value: impl Into<String>) -> Self {
        self.capital_goods_sales = Some(value.into());
        self
    }

    pub fn pro_rata_vat(mut self, value: impl Into<String>) -> Self {
        self.pro_rata_vat = Some(value.into());
        self
    }

    pub fn deducted_vat(mut self, value: impl Into<String>) -> Self {
        self.deducted_vat = Some(value.into());
        self
    }

    pub fn definitive_deductible_vat(mut self, value: impl Into<String>) -> Self {
        self.definitive_deductible_vat = Some(value.into());
        self
    }

    pub fn adjustment(mut self, value: impl Into<String>) -> Self {
        self.adjustment = Some(value.into());
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`VatProrataAdjustmentGetDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fiscal_year`](VatProrataAdjustmentGetDeclarationsResponseBuilder::fiscal_year)
    /// - [`turnover_with_deduction`](VatProrataAdjustmentGetDeclarationsResponseBuilder::turnover_with_deduction)
    /// - [`turnover_without_deduction`](VatProrataAdjustmentGetDeclarationsResponseBuilder::turnover_without_deduction)
    /// - [`capital_goods_sales`](VatProrataAdjustmentGetDeclarationsResponseBuilder::capital_goods_sales)
    /// - [`pro_rata_vat`](VatProrataAdjustmentGetDeclarationsResponseBuilder::pro_rata_vat)
    /// - [`deducted_vat`](VatProrataAdjustmentGetDeclarationsResponseBuilder::deducted_vat)
    /// - [`warnings`](VatProrataAdjustmentGetDeclarationsResponseBuilder::warnings)
    /// - [`source`](VatProrataAdjustmentGetDeclarationsResponseBuilder::source)
    pub fn build(self) -> Result<VatProrataAdjustmentGetDeclarationsResponse, BuildError> {
        Ok(VatProrataAdjustmentGetDeclarationsResponse {
            fiscal_year: self
                .fiscal_year
                .ok_or_else(|| BuildError::missing_field("fiscal_year"))?,
            provisional_percent: self.provisional_percent,
            computed_percent: self.computed_percent,
            definitive_percent: self.definitive_percent,
            turnover_with_deduction: self
                .turnover_with_deduction
                .ok_or_else(|| BuildError::missing_field("turnover_with_deduction"))?,
            turnover_without_deduction: self
                .turnover_without_deduction
                .ok_or_else(|| BuildError::missing_field("turnover_without_deduction"))?,
            capital_goods_sales: self
                .capital_goods_sales
                .ok_or_else(|| BuildError::missing_field("capital_goods_sales"))?,
            pro_rata_vat: self
                .pro_rata_vat
                .ok_or_else(|| BuildError::missing_field("pro_rata_vat"))?,
            deducted_vat: self
                .deducted_vat
                .ok_or_else(|| BuildError::missing_field("deducted_vat"))?,
            definitive_deductible_vat: self.definitive_deductible_vat,
            adjustment: self.adjustment,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
