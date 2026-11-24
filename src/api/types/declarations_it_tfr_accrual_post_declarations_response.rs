pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrAccrualPostDeclarationsResponse {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub month: i64,
    #[serde(default)]
    pub date: NaiveDate,
    #[serde(default)]
    pub rows: Vec<ItTfrAccrualPostDeclarationsResponseRowsItem>,
    #[serde(default)]
    pub totals: ItTfrAccrualPostDeclarationsResponseTotals,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl ItTfrAccrualPostDeclarationsResponse {
    pub fn builder() -> ItTfrAccrualPostDeclarationsResponseBuilder {
        <ItTfrAccrualPostDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrAccrualPostDeclarationsResponseBuilder {
    id: Option<String>,
    year: Option<i64>,
    month: Option<i64>,
    date: Option<NaiveDate>,
    rows: Option<Vec<ItTfrAccrualPostDeclarationsResponseRowsItem>>,
    totals: Option<ItTfrAccrualPostDeclarationsResponseTotals>,
    warnings: Option<Vec<String>>,
}

impl ItTfrAccrualPostDeclarationsResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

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

    pub fn rows(mut self, value: Vec<ItTfrAccrualPostDeclarationsResponseRowsItem>) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn totals(mut self, value: ItTfrAccrualPostDeclarationsResponseTotals) -> Self {
        self.totals = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItTfrAccrualPostDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ItTfrAccrualPostDeclarationsResponseBuilder::id)
    /// - [`year`](ItTfrAccrualPostDeclarationsResponseBuilder::year)
    /// - [`month`](ItTfrAccrualPostDeclarationsResponseBuilder::month)
    /// - [`date`](ItTfrAccrualPostDeclarationsResponseBuilder::date)
    /// - [`rows`](ItTfrAccrualPostDeclarationsResponseBuilder::rows)
    /// - [`totals`](ItTfrAccrualPostDeclarationsResponseBuilder::totals)
    /// - [`warnings`](ItTfrAccrualPostDeclarationsResponseBuilder::warnings)
    pub fn build(self) -> Result<ItTfrAccrualPostDeclarationsResponse, BuildError> {
        Ok(ItTfrAccrualPostDeclarationsResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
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
