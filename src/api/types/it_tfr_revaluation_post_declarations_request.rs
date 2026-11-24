pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrRevaluationPostDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(rename = "foiPreviousDecember")]
    #[serde(default)]
    pub foi_previous_december: String,
    #[serde(rename = "foiDecember")]
    #[serde(default)]
    pub foi_december: String,
    #[serde(default)]
    pub funds: Vec<ItTfrRevaluationPostDeclarationsRequestFundsItem>,
    #[serde(rename = "expenseAccountCode")]
    #[serde(default)]
    pub expense_account_code: String,
    #[serde(rename = "fundAccountCode")]
    #[serde(default)]
    pub fund_account_code: String,
    #[serde(rename = "taxAccountCode")]
    #[serde(default)]
    pub tax_account_code: String,
}

impl ItTfrRevaluationPostDeclarationsRequest {
    pub fn builder() -> ItTfrRevaluationPostDeclarationsRequestBuilder {
        <ItTfrRevaluationPostDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrRevaluationPostDeclarationsRequestBuilder {
    year: Option<i64>,
    foi_previous_december: Option<String>,
    foi_december: Option<String>,
    funds: Option<Vec<ItTfrRevaluationPostDeclarationsRequestFundsItem>>,
    expense_account_code: Option<String>,
    fund_account_code: Option<String>,
    tax_account_code: Option<String>,
}

impl ItTfrRevaluationPostDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn foi_previous_december(mut self, value: impl Into<String>) -> Self {
        self.foi_previous_december = Some(value.into());
        self
    }

    pub fn foi_december(mut self, value: impl Into<String>) -> Self {
        self.foi_december = Some(value.into());
        self
    }

    pub fn funds(mut self, value: Vec<ItTfrRevaluationPostDeclarationsRequestFundsItem>) -> Self {
        self.funds = Some(value);
        self
    }

    pub fn expense_account_code(mut self, value: impl Into<String>) -> Self {
        self.expense_account_code = Some(value.into());
        self
    }

    pub fn fund_account_code(mut self, value: impl Into<String>) -> Self {
        self.fund_account_code = Some(value.into());
        self
    }

    pub fn tax_account_code(mut self, value: impl Into<String>) -> Self {
        self.tax_account_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItTfrRevaluationPostDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](ItTfrRevaluationPostDeclarationsRequestBuilder::year)
    /// - [`foi_previous_december`](ItTfrRevaluationPostDeclarationsRequestBuilder::foi_previous_december)
    /// - [`foi_december`](ItTfrRevaluationPostDeclarationsRequestBuilder::foi_december)
    /// - [`funds`](ItTfrRevaluationPostDeclarationsRequestBuilder::funds)
    /// - [`expense_account_code`](ItTfrRevaluationPostDeclarationsRequestBuilder::expense_account_code)
    /// - [`fund_account_code`](ItTfrRevaluationPostDeclarationsRequestBuilder::fund_account_code)
    /// - [`tax_account_code`](ItTfrRevaluationPostDeclarationsRequestBuilder::tax_account_code)
    pub fn build(self) -> Result<ItTfrRevaluationPostDeclarationsRequest, BuildError> {
        Ok(ItTfrRevaluationPostDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            foi_previous_december: self
                .foi_previous_december
                .ok_or_else(|| BuildError::missing_field("foi_previous_december"))?,
            foi_december: self
                .foi_december
                .ok_or_else(|| BuildError::missing_field("foi_december"))?,
            funds: self
                .funds
                .ok_or_else(|| BuildError::missing_field("funds"))?,
            expense_account_code: self
                .expense_account_code
                .ok_or_else(|| BuildError::missing_field("expense_account_code"))?,
            fund_account_code: self
                .fund_account_code
                .ok_or_else(|| BuildError::missing_field("fund_account_code"))?,
            tax_account_code: self
                .tax_account_code
                .ok_or_else(|| BuildError::missing_field("tax_account_code"))?,
        })
    }
}
