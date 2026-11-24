pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrAccrualPostDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub month: i64,
    #[serde(rename = "includePaymentTypes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_payment_types: Option<Vec<String>>,
    #[serde(rename = "expenseAccountCode")]
    #[serde(default)]
    pub expense_account_code: String,
    #[serde(rename = "fundAccountCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fund_account_code: Option<String>,
    #[serde(rename = "payableAccountCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payable_account_code: Option<String>,
}

impl ItTfrAccrualPostDeclarationsRequest {
    pub fn builder() -> ItTfrAccrualPostDeclarationsRequestBuilder {
        <ItTfrAccrualPostDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrAccrualPostDeclarationsRequestBuilder {
    year: Option<i64>,
    month: Option<i64>,
    include_payment_types: Option<Vec<String>>,
    expense_account_code: Option<String>,
    fund_account_code: Option<String>,
    payable_account_code: Option<String>,
}

impl ItTfrAccrualPostDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn month(mut self, value: i64) -> Self {
        self.month = Some(value);
        self
    }

    pub fn include_payment_types(mut self, value: Vec<String>) -> Self {
        self.include_payment_types = Some(value);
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

    pub fn payable_account_code(mut self, value: impl Into<String>) -> Self {
        self.payable_account_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItTfrAccrualPostDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](ItTfrAccrualPostDeclarationsRequestBuilder::year)
    /// - [`month`](ItTfrAccrualPostDeclarationsRequestBuilder::month)
    /// - [`expense_account_code`](ItTfrAccrualPostDeclarationsRequestBuilder::expense_account_code)
    pub fn build(self) -> Result<ItTfrAccrualPostDeclarationsRequest, BuildError> {
        Ok(ItTfrAccrualPostDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            month: self
                .month
                .ok_or_else(|| BuildError::missing_field("month"))?,
            include_payment_types: self.include_payment_types,
            expense_account_code: self
                .expense_account_code
                .ok_or_else(|| BuildError::missing_field("expense_account_code"))?,
            fund_account_code: self.fund_account_code,
            payable_account_code: self.payable_account_code,
        })
    }
}
