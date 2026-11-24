pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IeRtdGenerateDeclarationsResponse {
    #[serde(default)]
    pub year: i64,
    #[serde(rename = "periodStart")]
    #[serde(default)]
    pub period_start: String,
    #[serde(rename = "periodEnd")]
    #[serde(default)]
    pub period_end: String,
    #[serde(rename = "taxRegNumber")]
    #[serde(default)]
    pub tax_reg_number: String,
    #[serde(default)]
    pub rows: Vec<IeRtdGenerateDeclarationsResponseRowsItem>,
    #[serde(default)]
    pub totals: IeRtdGenerateDeclarationsResponseTotals,
    #[serde(default)]
    pub counts: IeRtdGenerateDeclarationsResponseCounts,
    #[serde(rename = "fileName")]
    #[serde(default)]
    pub file_name: String,
    #[serde(default)]
    pub xml: String,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub notes: Vec<String>,
    #[serde(default)]
    pub source: String,
}

impl IeRtdGenerateDeclarationsResponse {
    pub fn builder() -> IeRtdGenerateDeclarationsResponseBuilder {
        <IeRtdGenerateDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IeRtdGenerateDeclarationsResponseBuilder {
    year: Option<i64>,
    period_start: Option<String>,
    period_end: Option<String>,
    tax_reg_number: Option<String>,
    rows: Option<Vec<IeRtdGenerateDeclarationsResponseRowsItem>>,
    totals: Option<IeRtdGenerateDeclarationsResponseTotals>,
    counts: Option<IeRtdGenerateDeclarationsResponseCounts>,
    file_name: Option<String>,
    xml: Option<String>,
    warnings: Option<Vec<String>>,
    notes: Option<Vec<String>>,
    source: Option<String>,
}

impl IeRtdGenerateDeclarationsResponseBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn period_start(mut self, value: impl Into<String>) -> Self {
        self.period_start = Some(value.into());
        self
    }

    pub fn period_end(mut self, value: impl Into<String>) -> Self {
        self.period_end = Some(value.into());
        self
    }

    pub fn tax_reg_number(mut self, value: impl Into<String>) -> Self {
        self.tax_reg_number = Some(value.into());
        self
    }

    pub fn rows(mut self, value: Vec<IeRtdGenerateDeclarationsResponseRowsItem>) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn totals(mut self, value: IeRtdGenerateDeclarationsResponseTotals) -> Self {
        self.totals = Some(value);
        self
    }

    pub fn counts(mut self, value: IeRtdGenerateDeclarationsResponseCounts) -> Self {
        self.counts = Some(value);
        self
    }

    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    pub fn xml(mut self, value: impl Into<String>) -> Self {
        self.xml = Some(value.into());
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    pub fn notes(mut self, value: Vec<String>) -> Self {
        self.notes = Some(value);
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`IeRtdGenerateDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](IeRtdGenerateDeclarationsResponseBuilder::year)
    /// - [`period_start`](IeRtdGenerateDeclarationsResponseBuilder::period_start)
    /// - [`period_end`](IeRtdGenerateDeclarationsResponseBuilder::period_end)
    /// - [`tax_reg_number`](IeRtdGenerateDeclarationsResponseBuilder::tax_reg_number)
    /// - [`rows`](IeRtdGenerateDeclarationsResponseBuilder::rows)
    /// - [`totals`](IeRtdGenerateDeclarationsResponseBuilder::totals)
    /// - [`counts`](IeRtdGenerateDeclarationsResponseBuilder::counts)
    /// - [`file_name`](IeRtdGenerateDeclarationsResponseBuilder::file_name)
    /// - [`xml`](IeRtdGenerateDeclarationsResponseBuilder::xml)
    /// - [`warnings`](IeRtdGenerateDeclarationsResponseBuilder::warnings)
    /// - [`notes`](IeRtdGenerateDeclarationsResponseBuilder::notes)
    /// - [`source`](IeRtdGenerateDeclarationsResponseBuilder::source)
    pub fn build(self) -> Result<IeRtdGenerateDeclarationsResponse, BuildError> {
        Ok(IeRtdGenerateDeclarationsResponse {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            period_start: self
                .period_start
                .ok_or_else(|| BuildError::missing_field("period_start"))?,
            period_end: self
                .period_end
                .ok_or_else(|| BuildError::missing_field("period_end"))?,
            tax_reg_number: self
                .tax_reg_number
                .ok_or_else(|| BuildError::missing_field("tax_reg_number"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
            totals: self
                .totals
                .ok_or_else(|| BuildError::missing_field("totals"))?,
            counts: self
                .counts
                .ok_or_else(|| BuildError::missing_field("counts"))?,
            file_name: self
                .file_name
                .ok_or_else(|| BuildError::missing_field("file_name"))?,
            xml: self.xml.ok_or_else(|| BuildError::missing_field("xml"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
            notes: self
                .notes
                .ok_or_else(|| BuildError::missing_field("notes"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
