pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrRevaluationComputeDeclarationsResponse {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub date: NaiveDate,
    #[serde(default)]
    pub rate: String,
    #[serde(default)]
    pub rows: Vec<ItTfrRevaluationComputeDeclarationsResponseRowsItem>,
    #[serde(default)]
    pub totals: ItTfrRevaluationComputeDeclarationsResponseTotals,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl ItTfrRevaluationComputeDeclarationsResponse {
    pub fn builder() -> ItTfrRevaluationComputeDeclarationsResponseBuilder {
        <ItTfrRevaluationComputeDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrRevaluationComputeDeclarationsResponseBuilder {
    year: Option<i64>,
    date: Option<NaiveDate>,
    rate: Option<String>,
    rows: Option<Vec<ItTfrRevaluationComputeDeclarationsResponseRowsItem>>,
    totals: Option<ItTfrRevaluationComputeDeclarationsResponseTotals>,
    warnings: Option<Vec<String>>,
}

impl ItTfrRevaluationComputeDeclarationsResponseBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn date(mut self, value: NaiveDate) -> Self {
        self.date = Some(value);
        self
    }

    pub fn rate(mut self, value: impl Into<String>) -> Self {
        self.rate = Some(value.into());
        self
    }

    pub fn rows(mut self, value: Vec<ItTfrRevaluationComputeDeclarationsResponseRowsItem>) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn totals(mut self, value: ItTfrRevaluationComputeDeclarationsResponseTotals) -> Self {
        self.totals = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItTfrRevaluationComputeDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](ItTfrRevaluationComputeDeclarationsResponseBuilder::year)
    /// - [`date`](ItTfrRevaluationComputeDeclarationsResponseBuilder::date)
    /// - [`rate`](ItTfrRevaluationComputeDeclarationsResponseBuilder::rate)
    /// - [`rows`](ItTfrRevaluationComputeDeclarationsResponseBuilder::rows)
    /// - [`totals`](ItTfrRevaluationComputeDeclarationsResponseBuilder::totals)
    /// - [`warnings`](ItTfrRevaluationComputeDeclarationsResponseBuilder::warnings)
    pub fn build(self) -> Result<ItTfrRevaluationComputeDeclarationsResponse, BuildError> {
        Ok(ItTfrRevaluationComputeDeclarationsResponse {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
            rate: self.rate.ok_or_else(|| BuildError::missing_field("rate"))?,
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
