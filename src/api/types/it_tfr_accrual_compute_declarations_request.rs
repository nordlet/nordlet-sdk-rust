pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrAccrualComputeDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub month: i64,
    #[serde(rename = "includePaymentTypes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_payment_types: Option<Vec<String>>,
}

impl ItTfrAccrualComputeDeclarationsRequest {
    pub fn builder() -> ItTfrAccrualComputeDeclarationsRequestBuilder {
        <ItTfrAccrualComputeDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrAccrualComputeDeclarationsRequestBuilder {
    year: Option<i64>,
    month: Option<i64>,
    include_payment_types: Option<Vec<String>>,
}

impl ItTfrAccrualComputeDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn month(mut self, value: i64) -> Self {
        self.month = Some(value);
        self
    }

    pub fn include_payment_types(mut self, value: Vec<String>) -> Self {
        self.include_payment_types = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItTfrAccrualComputeDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](ItTfrAccrualComputeDeclarationsRequestBuilder::year)
    /// - [`month`](ItTfrAccrualComputeDeclarationsRequestBuilder::month)
    pub fn build(self) -> Result<ItTfrAccrualComputeDeclarationsRequest, BuildError> {
        Ok(ItTfrAccrualComputeDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            month: self
                .month
                .ok_or_else(|| BuildError::missing_field("month"))?,
            include_payment_types: self.include_payment_types,
        })
    }
}
