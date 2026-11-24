pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VatProrataAdjustmentGetDeclarationsRequest {
    #[serde(rename = "fiscalYear")]
    #[serde(default)]
    pub fiscal_year: i64,
    #[serde(rename = "definitivePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definitive_percent: Option<String>,
}

impl VatProrataAdjustmentGetDeclarationsRequest {
    pub fn builder() -> VatProrataAdjustmentGetDeclarationsRequestBuilder {
        <VatProrataAdjustmentGetDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VatProrataAdjustmentGetDeclarationsRequestBuilder {
    fiscal_year: Option<i64>,
    definitive_percent: Option<String>,
}

impl VatProrataAdjustmentGetDeclarationsRequestBuilder {
    pub fn fiscal_year(mut self, value: i64) -> Self {
        self.fiscal_year = Some(value);
        self
    }

    pub fn definitive_percent(mut self, value: impl Into<String>) -> Self {
        self.definitive_percent = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`VatProrataAdjustmentGetDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fiscal_year`](VatProrataAdjustmentGetDeclarationsRequestBuilder::fiscal_year)
    pub fn build(self) -> Result<VatProrataAdjustmentGetDeclarationsRequest, BuildError> {
        Ok(VatProrataAdjustmentGetDeclarationsRequest {
            fiscal_year: self
                .fiscal_year
                .ok_or_else(|| BuildError::missing_field("fiscal_year"))?,
            definitive_percent: self.definitive_percent,
        })
    }
}
