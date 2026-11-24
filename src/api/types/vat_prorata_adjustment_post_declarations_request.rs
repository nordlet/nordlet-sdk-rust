pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VatProrataAdjustmentPostDeclarationsRequest {
    #[serde(rename = "fiscalYear")]
    #[serde(default)]
    pub fiscal_year: i64,
    #[serde(rename = "accountCode")]
    #[serde(default)]
    pub account_code: String,
    #[serde(rename = "definitivePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definitive_percent: Option<String>,
}

impl VatProrataAdjustmentPostDeclarationsRequest {
    pub fn builder() -> VatProrataAdjustmentPostDeclarationsRequestBuilder {
        <VatProrataAdjustmentPostDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VatProrataAdjustmentPostDeclarationsRequestBuilder {
    fiscal_year: Option<i64>,
    account_code: Option<String>,
    definitive_percent: Option<String>,
}

impl VatProrataAdjustmentPostDeclarationsRequestBuilder {
    pub fn fiscal_year(mut self, value: i64) -> Self {
        self.fiscal_year = Some(value);
        self
    }

    pub fn account_code(mut self, value: impl Into<String>) -> Self {
        self.account_code = Some(value.into());
        self
    }

    pub fn definitive_percent(mut self, value: impl Into<String>) -> Self {
        self.definitive_percent = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`VatProrataAdjustmentPostDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fiscal_year`](VatProrataAdjustmentPostDeclarationsRequestBuilder::fiscal_year)
    /// - [`account_code`](VatProrataAdjustmentPostDeclarationsRequestBuilder::account_code)
    pub fn build(self) -> Result<VatProrataAdjustmentPostDeclarationsRequest, BuildError> {
        Ok(VatProrataAdjustmentPostDeclarationsRequest {
            fiscal_year: self
                .fiscal_year
                .ok_or_else(|| BuildError::missing_field("fiscal_year"))?,
            account_code: self
                .account_code
                .ok_or_else(|| BuildError::missing_field("account_code"))?,
            definitive_percent: self.definitive_percent,
        })
    }
}
