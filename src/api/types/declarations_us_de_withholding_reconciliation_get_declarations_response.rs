pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsDeWithholdingReconciliationGetDeclarationsResponse {
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub year: f64,
    #[serde(rename = "taxpayerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taxpayer_id: Option<String>,
    #[serde(rename = "taxPeriodStarting")]
    #[serde(default)]
    pub tax_period_starting: String,
    #[serde(rename = "taxPeriodEnding")]
    #[serde(default)]
    pub tax_period_ending: String,
    #[serde(default)]
    pub line1: String,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub line2: f64,
    #[serde(default)]
    pub line3: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line4: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line5a: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line5b: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line6: Option<String>,
    #[serde(default)]
    pub worksheet: Vec<UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItem>,
    #[serde(rename = "totalTaxPaid")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_tax_paid: Option<String>,
    #[serde(rename = "totalTaxWithheld")]
    #[serde(default)]
    pub total_tax_withheld: String,
    #[serde(default)]
    pub source: String,
}

impl UsDeWithholdingReconciliationGetDeclarationsResponse {
    pub fn builder() -> UsDeWithholdingReconciliationGetDeclarationsResponseBuilder {
        <UsDeWithholdingReconciliationGetDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsDeWithholdingReconciliationGetDeclarationsResponseBuilder {
    year: Option<f64>,
    taxpayer_id: Option<String>,
    tax_period_starting: Option<String>,
    tax_period_ending: Option<String>,
    line1: Option<String>,
    line2: Option<f64>,
    line3: Option<String>,
    line4: Option<String>,
    line5a: Option<String>,
    line5b: Option<String>,
    line6: Option<String>,
    worksheet: Option<Vec<UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItem>>,
    total_tax_paid: Option<String>,
    total_tax_withheld: Option<String>,
    source: Option<String>,
}

impl UsDeWithholdingReconciliationGetDeclarationsResponseBuilder {
    pub fn year(mut self, value: f64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn taxpayer_id(mut self, value: impl Into<String>) -> Self {
        self.taxpayer_id = Some(value.into());
        self
    }

    pub fn tax_period_starting(mut self, value: impl Into<String>) -> Self {
        self.tax_period_starting = Some(value.into());
        self
    }

    pub fn tax_period_ending(mut self, value: impl Into<String>) -> Self {
        self.tax_period_ending = Some(value.into());
        self
    }

    pub fn line1(mut self, value: impl Into<String>) -> Self {
        self.line1 = Some(value.into());
        self
    }

    pub fn line2(mut self, value: f64) -> Self {
        self.line2 = Some(value);
        self
    }

    pub fn line3(mut self, value: impl Into<String>) -> Self {
        self.line3 = Some(value.into());
        self
    }

    pub fn line4(mut self, value: impl Into<String>) -> Self {
        self.line4 = Some(value.into());
        self
    }

    pub fn line5a(mut self, value: impl Into<String>) -> Self {
        self.line5a = Some(value.into());
        self
    }

    pub fn line5b(mut self, value: impl Into<String>) -> Self {
        self.line5b = Some(value.into());
        self
    }

    pub fn line6(mut self, value: impl Into<String>) -> Self {
        self.line6 = Some(value.into());
        self
    }

    pub fn worksheet(
        mut self,
        value: Vec<UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItem>,
    ) -> Self {
        self.worksheet = Some(value);
        self
    }

    pub fn total_tax_paid(mut self, value: impl Into<String>) -> Self {
        self.total_tax_paid = Some(value.into());
        self
    }

    pub fn total_tax_withheld(mut self, value: impl Into<String>) -> Self {
        self.total_tax_withheld = Some(value.into());
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsDeWithholdingReconciliationGetDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](UsDeWithholdingReconciliationGetDeclarationsResponseBuilder::year)
    /// - [`tax_period_starting`](UsDeWithholdingReconciliationGetDeclarationsResponseBuilder::tax_period_starting)
    /// - [`tax_period_ending`](UsDeWithholdingReconciliationGetDeclarationsResponseBuilder::tax_period_ending)
    /// - [`line1`](UsDeWithholdingReconciliationGetDeclarationsResponseBuilder::line1)
    /// - [`line2`](UsDeWithholdingReconciliationGetDeclarationsResponseBuilder::line2)
    /// - [`line3`](UsDeWithholdingReconciliationGetDeclarationsResponseBuilder::line3)
    /// - [`worksheet`](UsDeWithholdingReconciliationGetDeclarationsResponseBuilder::worksheet)
    /// - [`total_tax_withheld`](UsDeWithholdingReconciliationGetDeclarationsResponseBuilder::total_tax_withheld)
    /// - [`source`](UsDeWithholdingReconciliationGetDeclarationsResponseBuilder::source)
    pub fn build(self) -> Result<UsDeWithholdingReconciliationGetDeclarationsResponse, BuildError> {
        Ok(UsDeWithholdingReconciliationGetDeclarationsResponse {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            taxpayer_id: self.taxpayer_id,
            tax_period_starting: self
                .tax_period_starting
                .ok_or_else(|| BuildError::missing_field("tax_period_starting"))?,
            tax_period_ending: self
                .tax_period_ending
                .ok_or_else(|| BuildError::missing_field("tax_period_ending"))?,
            line1: self
                .line1
                .ok_or_else(|| BuildError::missing_field("line1"))?,
            line2: self
                .line2
                .ok_or_else(|| BuildError::missing_field("line2"))?,
            line3: self
                .line3
                .ok_or_else(|| BuildError::missing_field("line3"))?,
            line4: self.line4,
            line5a: self.line5a,
            line5b: self.line5b,
            line6: self.line6,
            worksheet: self
                .worksheet
                .ok_or_else(|| BuildError::missing_field("worksheet"))?,
            total_tax_paid: self.total_tax_paid,
            total_tax_withheld: self
                .total_tax_withheld
                .ok_or_else(|| BuildError::missing_field("total_tax_withheld"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
