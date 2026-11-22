pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItem {
    #[serde(rename = "runId")]
    #[serde(default)]
    pub run_id: String,
    #[serde(rename = "periodStart")]
    #[serde(default)]
    pub period_start: String,
    #[serde(rename = "periodEnd")]
    #[serde(default)]
    pub period_end: String,
    #[serde(rename = "payDate")]
    #[serde(default)]
    pub pay_date: NaiveDate,
    #[serde(rename = "basisOfPay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis_of_pay:
        Option<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPay>,
    #[serde(rename = "hoursWorked")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours_worked: Option<String>,
    #[serde(rename = "regularPay")]
    #[serde(default)]
    pub regular_pay: String,
    #[serde(rename = "overtimePay")]
    #[serde(default)]
    pub overtime_pay: String,
    #[serde(rename = "overtimeHours")]
    #[serde(default)]
    pub overtime_hours: String,
    #[serde(rename = "straightTimeEarnings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub straight_time_earnings: Option<String>,
    #[serde(rename = "overtimePremium")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overtime_premium: Option<String>,
    #[serde(default)]
    pub additions:
        Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItem>,
    #[serde(default)]
    pub deductions:
        Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItem>,
    #[serde(rename = "totalWages")]
    #[serde(default)]
    pub total_wages: String,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItem {
    pub fn builder() -> UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder {
        <UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder {
    run_id: Option<String>,
    period_start: Option<String>,
    period_end: Option<String>,
    pay_date: Option<NaiveDate>,
    basis_of_pay:
        Option<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPay>,
    hours_worked: Option<String>,
    regular_pay: Option<String>,
    overtime_pay: Option<String>,
    overtime_hours: Option<String>,
    straight_time_earnings: Option<String>,
    overtime_premium: Option<String>,
    additions:
        Option<Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItem>>,
    deductions:
        Option<Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItem>>,
    total_wages: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder {
    pub fn run_id(mut self, value: impl Into<String>) -> Self {
        self.run_id = Some(value.into());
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

    pub fn pay_date(mut self, value: NaiveDate) -> Self {
        self.pay_date = Some(value);
        self
    }

    pub fn basis_of_pay(
        mut self,
        value: UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPay,
    ) -> Self {
        self.basis_of_pay = Some(value);
        self
    }

    pub fn hours_worked(mut self, value: impl Into<String>) -> Self {
        self.hours_worked = Some(value.into());
        self
    }

    pub fn regular_pay(mut self, value: impl Into<String>) -> Self {
        self.regular_pay = Some(value.into());
        self
    }

    pub fn overtime_pay(mut self, value: impl Into<String>) -> Self {
        self.overtime_pay = Some(value.into());
        self
    }

    pub fn overtime_hours(mut self, value: impl Into<String>) -> Self {
        self.overtime_hours = Some(value.into());
        self
    }

    pub fn straight_time_earnings(mut self, value: impl Into<String>) -> Self {
        self.straight_time_earnings = Some(value.into());
        self
    }

    pub fn overtime_premium(mut self, value: impl Into<String>) -> Self {
        self.overtime_premium = Some(value.into());
        self
    }

    pub fn additions(
        mut self,
        value: Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItem>,
    ) -> Self {
        self.additions = Some(value);
        self
    }

    pub fn deductions(
        mut self,
        value: Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItem>,
    ) -> Self {
        self.deductions = Some(value);
        self
    }

    pub fn total_wages(mut self, value: impl Into<String>) -> Self {
        self.total_wages = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`run_id`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder::run_id)
    /// - [`period_start`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder::period_start)
    /// - [`period_end`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder::period_end)
    /// - [`pay_date`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder::pay_date)
    /// - [`regular_pay`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder::regular_pay)
    /// - [`overtime_pay`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder::overtime_pay)
    /// - [`overtime_hours`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder::overtime_hours)
    /// - [`additions`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder::additions)
    /// - [`deductions`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder::deductions)
    /// - [`total_wages`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBuilder::total_wages)
    pub fn build(
        self,
    ) -> Result<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItem, BuildError> {
        Ok(
            UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItem {
                run_id: self
                    .run_id
                    .ok_or_else(|| BuildError::missing_field("run_id"))?,
                period_start: self
                    .period_start
                    .ok_or_else(|| BuildError::missing_field("period_start"))?,
                period_end: self
                    .period_end
                    .ok_or_else(|| BuildError::missing_field("period_end"))?,
                pay_date: self
                    .pay_date
                    .ok_or_else(|| BuildError::missing_field("pay_date"))?,
                basis_of_pay: self.basis_of_pay,
                hours_worked: self.hours_worked,
                regular_pay: self
                    .regular_pay
                    .ok_or_else(|| BuildError::missing_field("regular_pay"))?,
                overtime_pay: self
                    .overtime_pay
                    .ok_or_else(|| BuildError::missing_field("overtime_pay"))?,
                overtime_hours: self
                    .overtime_hours
                    .ok_or_else(|| BuildError::missing_field("overtime_hours"))?,
                straight_time_earnings: self.straight_time_earnings,
                overtime_premium: self.overtime_premium,
                additions: self
                    .additions
                    .ok_or_else(|| BuildError::missing_field("additions"))?,
                deductions: self
                    .deductions
                    .ok_or_else(|| BuildError::missing_field("deductions"))?,
                total_wages: self
                    .total_wages
                    .ok_or_else(|| BuildError::missing_field("total_wages"))?,
            },
        )
    }
}
