pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrAccrualComputeDeclarationsResponse {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub month: i64,
    #[serde(default)]
    pub date: NaiveDate,
    #[serde(default)]
    pub rows: Vec<ItTfrAccrualComputeDeclarationsResponseRowsItem>,
    #[serde(default)]
    pub totals: ItTfrAccrualComputeDeclarationsResponseTotals,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl ItTfrAccrualComputeDeclarationsResponse {
    pub fn builder() -> ItTfrAccrualComputeDeclarationsResponseBuilder {
        <ItTfrAccrualComputeDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrAccrualComputeDeclarationsResponseBuilder {
    year: Option<i64>,
    month: Option<i64>,
    date: Option<NaiveDate>,
    rows: Option<Vec<ItTfrAccrualComputeDeclarationsResponseRowsItem>>,
    totals: Option<ItTfrAccrualComputeDeclarationsResponseTotals>,
    warnings: Option<Vec<String>>,
}

impl ItTfrAccrualComputeDeclarationsResponseBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn month(mut self, value: i64) -> Self {
        self.month = Some(value);
        self
    }

    pub fn date(mut self, value: NaiveDate) -> Self {
        self.date = Some(value);
        self
    }

    pub fn rows(mut self, value: Vec<ItTfrAccrualComputeDeclarationsResponseRowsItem>) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn totals(mut self, value: ItTfrAccrualComputeDeclarationsResponseTotals) -> Self {
        self.totals = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItTfrAccrualComputeDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](ItTfrAccrualComputeDeclarationsResponseBuilder::year)
    /// - [`month`](ItTfrAccrualComputeDeclarationsResponseBuilder::month)
    /// - [`date`](ItTfrAccrualComputeDeclarationsResponseBuilder::date)
    /// - [`rows`](ItTfrAccrualComputeDeclarationsResponseBuilder::rows)
    /// - [`totals`](ItTfrAccrualComputeDeclarationsResponseBuilder::totals)
    /// - [`warnings`](ItTfrAccrualComputeDeclarationsResponseBuilder::warnings)
    pub fn build(self) -> Result<ItTfrAccrualComputeDeclarationsResponse, BuildError> {
        Ok(ItTfrAccrualComputeDeclarationsResponse {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            month: self
                .month
                .ok_or_else(|| BuildError::missing_field("month"))?,
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
            totals: self
                .totals
                .ok_or_else(|| BuildError::missing_field("totals"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
