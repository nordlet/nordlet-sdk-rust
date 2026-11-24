pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EuOssNonUnionComputeDeclarationsResponse {
    #[serde(rename = "periodYear")]
    #[serde(default)]
    pub period_year: i64,
    #[serde(rename = "fromDate")]
    #[serde(default)]
    pub from_date: NaiveDate,
    #[serde(rename = "toDate")]
    #[serde(default)]
    pub to_date: NaiveDate,
    #[serde(rename = "memberStateOfIdentification")]
    #[serde(default)]
    pub member_state_of_identification: String,
    #[serde(default)]
    pub rows: Vec<EuOssNonUnionComputeDeclarationsResponseRowsItem>,
    #[serde(default)]
    pub totals: EuOssNonUnionComputeDeclarationsResponseTotals,
    #[serde(default)]
    pub corrections: Vec<EuOssNonUnionComputeDeclarationsResponseCorrectionsItem>,
    #[serde(rename = "correctionsTotal")]
    #[serde(default)]
    pub corrections_total: EuOssNonUnionComputeDeclarationsResponseCorrectionsTotal,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(rename = "periodQuarter")]
    #[serde(default)]
    pub period_quarter: i64,
}

impl EuOssNonUnionComputeDeclarationsResponse {
    pub fn builder() -> EuOssNonUnionComputeDeclarationsResponseBuilder {
        <EuOssNonUnionComputeDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EuOssNonUnionComputeDeclarationsResponseBuilder {
    period_year: Option<i64>,
    from_date: Option<NaiveDate>,
    to_date: Option<NaiveDate>,
    member_state_of_identification: Option<String>,
    rows: Option<Vec<EuOssNonUnionComputeDeclarationsResponseRowsItem>>,
    totals: Option<EuOssNonUnionComputeDeclarationsResponseTotals>,
    corrections: Option<Vec<EuOssNonUnionComputeDeclarationsResponseCorrectionsItem>>,
    corrections_total: Option<EuOssNonUnionComputeDeclarationsResponseCorrectionsTotal>,
    warnings: Option<Vec<String>>,
    period_quarter: Option<i64>,
}

impl EuOssNonUnionComputeDeclarationsResponseBuilder {
    pub fn period_year(mut self, value: i64) -> Self {
        self.period_year = Some(value);
        self
    }

    pub fn from_date(mut self, value: NaiveDate) -> Self {
        self.from_date = Some(value);
        self
    }

    pub fn to_date(mut self, value: NaiveDate) -> Self {
        self.to_date = Some(value);
        self
    }

    pub fn member_state_of_identification(mut self, value: impl Into<String>) -> Self {
        self.member_state_of_identification = Some(value.into());
        self
    }

    pub fn rows(mut self, value: Vec<EuOssNonUnionComputeDeclarationsResponseRowsItem>) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn totals(mut self, value: EuOssNonUnionComputeDeclarationsResponseTotals) -> Self {
        self.totals = Some(value);
        self
    }

    pub fn corrections(
        mut self,
        value: Vec<EuOssNonUnionComputeDeclarationsResponseCorrectionsItem>,
    ) -> Self {
        self.corrections = Some(value);
        self
    }

    pub fn corrections_total(
        mut self,
        value: EuOssNonUnionComputeDeclarationsResponseCorrectionsTotal,
    ) -> Self {
        self.corrections_total = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    pub fn period_quarter(mut self, value: i64) -> Self {
        self.period_quarter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EuOssNonUnionComputeDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`period_year`](EuOssNonUnionComputeDeclarationsResponseBuilder::period_year)
    /// - [`from_date`](EuOssNonUnionComputeDeclarationsResponseBuilder::from_date)
    /// - [`to_date`](EuOssNonUnionComputeDeclarationsResponseBuilder::to_date)
    /// - [`member_state_of_identification`](EuOssNonUnionComputeDeclarationsResponseBuilder::member_state_of_identification)
    /// - [`rows`](EuOssNonUnionComputeDeclarationsResponseBuilder::rows)
    /// - [`totals`](EuOssNonUnionComputeDeclarationsResponseBuilder::totals)
    /// - [`corrections`](EuOssNonUnionComputeDeclarationsResponseBuilder::corrections)
    /// - [`corrections_total`](EuOssNonUnionComputeDeclarationsResponseBuilder::corrections_total)
    /// - [`warnings`](EuOssNonUnionComputeDeclarationsResponseBuilder::warnings)
    /// - [`period_quarter`](EuOssNonUnionComputeDeclarationsResponseBuilder::period_quarter)
    pub fn build(self) -> Result<EuOssNonUnionComputeDeclarationsResponse, BuildError> {
        Ok(EuOssNonUnionComputeDeclarationsResponse {
            period_year: self
                .period_year
                .ok_or_else(|| BuildError::missing_field("period_year"))?,
            from_date: self
                .from_date
                .ok_or_else(|| BuildError::missing_field("from_date"))?,
            to_date: self
                .to_date
                .ok_or_else(|| BuildError::missing_field("to_date"))?,
            member_state_of_identification: self
                .member_state_of_identification
                .ok_or_else(|| BuildError::missing_field("member_state_of_identification"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
            totals: self
                .totals
                .ok_or_else(|| BuildError::missing_field("totals"))?,
            corrections: self
                .corrections
                .ok_or_else(|| BuildError::missing_field("corrections"))?,
            corrections_total: self
                .corrections_total
                .ok_or_else(|| BuildError::missing_field("corrections_total"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
            period_quarter: self
                .period_quarter
                .ok_or_else(|| BuildError::missing_field("period_quarter"))?,
        })
    }
}
