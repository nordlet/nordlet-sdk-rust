pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GbP45GetDeclarationsResponse {
    #[serde(rename = "taxYear")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub tax_year: f64,
    #[serde(rename = "completedOn")]
    #[serde(default)]
    pub completed_on: String,
    #[serde(default)]
    pub employer: GbP45GetDeclarationsResponseEmployer,
    #[serde(default)]
    pub employee: GbP45GetDeclarationsResponseEmployee,
    #[serde(rename = "studentLoanDeductionsToContinue")]
    #[serde(default)]
    pub student_loan_deductions_to_continue: bool,
    #[serde(rename = "taxCode")]
    #[serde(default)]
    pub tax_code: String,
    #[serde(rename = "week1Month1")]
    #[serde(default)]
    pub week1_month1: bool,
    #[serde(rename = "lastEntries")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_entries: Option<GbP45GetDeclarationsResponseLastEntries>,
    #[serde(rename = "thisEmployment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub this_employment: Option<GbP45GetDeclarationsResponseThisEmployment>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub source: String,
}

impl GbP45GetDeclarationsResponse {
    pub fn builder() -> GbP45GetDeclarationsResponseBuilder {
        <GbP45GetDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP45GetDeclarationsResponseBuilder {
    tax_year: Option<f64>,
    completed_on: Option<String>,
    employer: Option<GbP45GetDeclarationsResponseEmployer>,
    employee: Option<GbP45GetDeclarationsResponseEmployee>,
    student_loan_deductions_to_continue: Option<bool>,
    tax_code: Option<String>,
    week1_month1: Option<bool>,
    last_entries: Option<GbP45GetDeclarationsResponseLastEntries>,
    this_employment: Option<GbP45GetDeclarationsResponseThisEmployment>,
    warnings: Option<Vec<String>>,
    source: Option<String>,
}

impl GbP45GetDeclarationsResponseBuilder {
    pub fn tax_year(mut self, value: f64) -> Self {
        self.tax_year = Some(value);
        self
    }

    pub fn completed_on(mut self, value: impl Into<String>) -> Self {
        self.completed_on = Some(value.into());
        self
    }

    pub fn employer(mut self, value: GbP45GetDeclarationsResponseEmployer) -> Self {
        self.employer = Some(value);
        self
    }

    pub fn employee(mut self, value: GbP45GetDeclarationsResponseEmployee) -> Self {
        self.employee = Some(value);
        self
    }

    pub fn student_loan_deductions_to_continue(mut self, value: bool) -> Self {
        self.student_loan_deductions_to_continue = Some(value);
        self
    }

    pub fn tax_code(mut self, value: impl Into<String>) -> Self {
        self.tax_code = Some(value.into());
        self
    }

    pub fn week1_month1(mut self, value: bool) -> Self {
        self.week1_month1 = Some(value);
        self
    }

    pub fn last_entries(mut self, value: GbP45GetDeclarationsResponseLastEntries) -> Self {
        self.last_entries = Some(value);
        self
    }

    pub fn this_employment(mut self, value: GbP45GetDeclarationsResponseThisEmployment) -> Self {
        self.this_employment = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GbP45GetDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tax_year`](GbP45GetDeclarationsResponseBuilder::tax_year)
    /// - [`completed_on`](GbP45GetDeclarationsResponseBuilder::completed_on)
    /// - [`employer`](GbP45GetDeclarationsResponseBuilder::employer)
    /// - [`employee`](GbP45GetDeclarationsResponseBuilder::employee)
    /// - [`student_loan_deductions_to_continue`](GbP45GetDeclarationsResponseBuilder::student_loan_deductions_to_continue)
    /// - [`tax_code`](GbP45GetDeclarationsResponseBuilder::tax_code)
    /// - [`week1_month1`](GbP45GetDeclarationsResponseBuilder::week1_month1)
    /// - [`warnings`](GbP45GetDeclarationsResponseBuilder::warnings)
    /// - [`source`](GbP45GetDeclarationsResponseBuilder::source)
    pub fn build(self) -> Result<GbP45GetDeclarationsResponse, BuildError> {
        Ok(GbP45GetDeclarationsResponse {
            tax_year: self
                .tax_year
                .ok_or_else(|| BuildError::missing_field("tax_year"))?,
            completed_on: self
                .completed_on
                .ok_or_else(|| BuildError::missing_field("completed_on"))?,
            employer: self
                .employer
                .ok_or_else(|| BuildError::missing_field("employer"))?,
            employee: self
                .employee
                .ok_or_else(|| BuildError::missing_field("employee"))?,
            student_loan_deductions_to_continue: self
                .student_loan_deductions_to_continue
                .ok_or_else(|| BuildError::missing_field("student_loan_deductions_to_continue"))?,
            tax_code: self
                .tax_code
                .ok_or_else(|| BuildError::missing_field("tax_code"))?,
            week1_month1: self
                .week1_month1
                .ok_or_else(|| BuildError::missing_field("week1_month1"))?,
            last_entries: self.last_entries,
            this_employment: self.this_employment,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
