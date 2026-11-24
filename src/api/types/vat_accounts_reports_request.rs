pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VatAccountsReportsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub month: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub months: Option<i64>,
}

impl VatAccountsReportsRequest {
    pub fn builder() -> VatAccountsReportsRequestBuilder {
        <VatAccountsReportsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VatAccountsReportsRequestBuilder {
    year: Option<i64>,
    month: Option<i64>,
    months: Option<i64>,
}

impl VatAccountsReportsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn month(mut self, value: i64) -> Self {
        self.month = Some(value);
        self
    }

    pub fn months(mut self, value: i64) -> Self {
        self.months = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`VatAccountsReportsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](VatAccountsReportsRequestBuilder::year)
    /// - [`month`](VatAccountsReportsRequestBuilder::month)
    pub fn build(self) -> Result<VatAccountsReportsRequest, BuildError> {
        Ok(VatAccountsReportsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            month: self
                .month
                .ok_or_else(|| BuildError::missing_field("month"))?,
            months: self.months,
        })
    }
}
