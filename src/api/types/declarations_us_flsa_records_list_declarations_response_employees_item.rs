pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItem {
    #[serde(rename = "employeeId")]
    #[serde(default)]
    pub employee_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(rename = "firstName")]
    #[serde(default)]
    pub first_name: String,
    #[serde(rename = "lastName")]
    #[serde(default)]
    pub last_name: String,
    #[serde(default)]
    pub address: UsFlsaRecordsListDeclarationsResponseEmployeesItemAddress,
    #[serde(rename = "birthDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sex: Option<UsFlsaRecordsListDeclarationsResponseEmployeesItemSex>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occupation: Option<String>,
    #[serde(rename = "workweekStart")]
    #[serde(default)]
    pub workweek_start: UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStart,
    #[serde(default)]
    pub exempt: bool,
    #[serde(default)]
    pub workweeks: Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItem>,
    #[serde(rename = "payPeriods")]
    #[serde(default)]
    pub pay_periods: Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItem>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItem {
    pub fn builder() -> UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder {
        <UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder {
    employee_id: Option<String>,
    code: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    address: Option<UsFlsaRecordsListDeclarationsResponseEmployeesItemAddress>,
    birth_date: Option<NaiveDate>,
    sex: Option<UsFlsaRecordsListDeclarationsResponseEmployeesItemSex>,
    occupation: Option<String>,
    workweek_start: Option<UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStart>,
    exempt: Option<bool>,
    workweeks: Option<Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItem>>,
    pay_periods: Option<Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItem>>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder {
    pub fn employee_id(mut self, value: impl Into<String>) -> Self {
        self.employee_id = Some(value.into());
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    pub fn address(
        mut self,
        value: UsFlsaRecordsListDeclarationsResponseEmployeesItemAddress,
    ) -> Self {
        self.address = Some(value);
        self
    }

    pub fn birth_date(mut self, value: NaiveDate) -> Self {
        self.birth_date = Some(value);
        self
    }

    pub fn sex(mut self, value: UsFlsaRecordsListDeclarationsResponseEmployeesItemSex) -> Self {
        self.sex = Some(value);
        self
    }

    pub fn occupation(mut self, value: impl Into<String>) -> Self {
        self.occupation = Some(value.into());
        self
    }

    pub fn workweek_start(
        mut self,
        value: UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStart,
    ) -> Self {
        self.workweek_start = Some(value);
        self
    }

    pub fn exempt(mut self, value: bool) -> Self {
        self.exempt = Some(value);
        self
    }

    pub fn workweeks(
        mut self,
        value: Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItem>,
    ) -> Self {
        self.workweeks = Some(value);
        self
    }

    pub fn pay_periods(
        mut self,
        value: Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItem>,
    ) -> Self {
        self.pay_periods = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsFlsaRecordsListDeclarationsResponseEmployeesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`employee_id`](UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder::employee_id)
    /// - [`first_name`](UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder::first_name)
    /// - [`last_name`](UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder::last_name)
    /// - [`address`](UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder::address)
    /// - [`workweek_start`](UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder::workweek_start)
    /// - [`exempt`](UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder::exempt)
    /// - [`workweeks`](UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder::workweeks)
    /// - [`pay_periods`](UsFlsaRecordsListDeclarationsResponseEmployeesItemBuilder::pay_periods)
    pub fn build(self) -> Result<UsFlsaRecordsListDeclarationsResponseEmployeesItem, BuildError> {
        Ok(UsFlsaRecordsListDeclarationsResponseEmployeesItem {
            employee_id: self
                .employee_id
                .ok_or_else(|| BuildError::missing_field("employee_id"))?,
            code: self.code,
            first_name: self
                .first_name
                .ok_or_else(|| BuildError::missing_field("first_name"))?,
            last_name: self
                .last_name
                .ok_or_else(|| BuildError::missing_field("last_name"))?,
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            birth_date: self.birth_date,
            sex: self.sex,
            occupation: self.occupation,
            workweek_start: self
                .workweek_start
                .ok_or_else(|| BuildError::missing_field("workweek_start"))?,
            exempt: self
                .exempt
                .ok_or_else(|| BuildError::missing_field("exempt"))?,
            workweeks: self
                .workweeks
                .ok_or_else(|| BuildError::missing_field("workweeks"))?,
            pay_periods: self
                .pay_periods
                .ok_or_else(|| BuildError::missing_field("pay_periods"))?,
        })
    }
}
