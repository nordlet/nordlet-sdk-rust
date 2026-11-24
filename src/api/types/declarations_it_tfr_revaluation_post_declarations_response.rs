pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrRevaluationPostDeclarationsResponse {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub date: NaiveDate,
    #[serde(default)]
    pub rate: String,
    #[serde(default)]
    pub rows: Vec<ItTfrRevaluationPostDeclarationsResponseRowsItem>,
    #[serde(default)]
    pub totals: ItTfrRevaluationPostDeclarationsResponseTotals,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl ItTfrRevaluationPostDeclarationsResponse {
    pub fn builder() -> ItTfrRevaluationPostDeclarationsResponseBuilder {
        <ItTfrRevaluationPostDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrRevaluationPostDeclarationsResponseBuilder {
    id: Option<String>,
    year: Option<i64>,
    date: Option<NaiveDate>,
    rate: Option<String>,
    rows: Option<Vec<ItTfrRevaluationPostDeclarationsResponseRowsItem>>,
    totals: Option<ItTfrRevaluationPostDeclarationsResponseTotals>,
    warnings: Option<Vec<String>>,
}

impl ItTfrRevaluationPostDeclarationsResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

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

    pub fn rows(mut self, value: Vec<ItTfrRevaluationPostDeclarationsResponseRowsItem>) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn totals(mut self, value: ItTfrRevaluationPostDeclarationsResponseTotals) -> Self {
        self.totals = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItTfrRevaluationPostDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ItTfrRevaluationPostDeclarationsResponseBuilder::id)
    /// - [`year`](ItTfrRevaluationPostDeclarationsResponseBuilder::year)
    /// - [`date`](ItTfrRevaluationPostDeclarationsResponseBuilder::date)
    /// - [`rate`](ItTfrRevaluationPostDeclarationsResponseBuilder::rate)
    /// - [`rows`](ItTfrRevaluationPostDeclarationsResponseBuilder::rows)
    /// - [`totals`](ItTfrRevaluationPostDeclarationsResponseBuilder::totals)
    /// - [`warnings`](ItTfrRevaluationPostDeclarationsResponseBuilder::warnings)
    pub fn build(self) -> Result<ItTfrRevaluationPostDeclarationsResponse, BuildError> {
        Ok(ItTfrRevaluationPostDeclarationsResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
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
