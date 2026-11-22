pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsDeWithholdingReconciliationGetDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(rename = "taxPaid")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_paid: Option<Vec<String>>,
}

impl UsDeWithholdingReconciliationGetDeclarationsRequest {
    pub fn builder() -> UsDeWithholdingReconciliationGetDeclarationsRequestBuilder {
        <UsDeWithholdingReconciliationGetDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsDeWithholdingReconciliationGetDeclarationsRequestBuilder {
    year: Option<i64>,
    tax_paid: Option<Vec<String>>,
}

impl UsDeWithholdingReconciliationGetDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn tax_paid(mut self, value: Vec<String>) -> Self {
        self.tax_paid = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsDeWithholdingReconciliationGetDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](UsDeWithholdingReconciliationGetDeclarationsRequestBuilder::year)
    pub fn build(self) -> Result<UsDeWithholdingReconciliationGetDeclarationsRequest, BuildError> {
        Ok(UsDeWithholdingReconciliationGetDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            tax_paid: self.tax_paid,
        })
    }
}
