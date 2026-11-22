pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItem {
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub end: String,
    #[serde(default)]
    pub hours: String,
    #[serde(rename = "overtimeHours")]
    #[serde(default)]
    pub overtime_hours: String,
    #[serde(default)]
    pub days: Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItem>,
    #[serde(rename = "regularRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regular_rate: Option<String>,
    #[serde(rename = "straightTimeEarnings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub straight_time_earnings: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItem {
    pub fn builder() -> UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemBuilder {
        <UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemBuilder {
    start: Option<String>,
    end: Option<String>,
    hours: Option<String>,
    overtime_hours: Option<String>,
    days: Option<Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItem>>,
    regular_rate: Option<String>,
    straight_time_earnings: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemBuilder {
    pub fn start(mut self, value: impl Into<String>) -> Self {
        self.start = Some(value.into());
        self
    }

    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    pub fn hours(mut self, value: impl Into<String>) -> Self {
        self.hours = Some(value.into());
        self
    }

    pub fn overtime_hours(mut self, value: impl Into<String>) -> Self {
        self.overtime_hours = Some(value.into());
        self
    }

    pub fn days(
        mut self,
        value: Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItem>,
    ) -> Self {
        self.days = Some(value);
        self
    }

    pub fn regular_rate(mut self, value: impl Into<String>) -> Self {
        self.regular_rate = Some(value.into());
        self
    }

    pub fn straight_time_earnings(mut self, value: impl Into<String>) -> Self {
        self.straight_time_earnings = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start`](UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemBuilder::start)
    /// - [`end`](UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemBuilder::end)
    /// - [`hours`](UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemBuilder::hours)
    /// - [`overtime_hours`](UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemBuilder::overtime_hours)
    /// - [`days`](UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemBuilder::days)
    pub fn build(
        self,
    ) -> Result<UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItem, BuildError> {
        Ok(
            UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItem {
                start: self
                    .start
                    .ok_or_else(|| BuildError::missing_field("start"))?,
                end: self.end.ok_or_else(|| BuildError::missing_field("end"))?,
                hours: self
                    .hours
                    .ok_or_else(|| BuildError::missing_field("hours"))?,
                overtime_hours: self
                    .overtime_hours
                    .ok_or_else(|| BuildError::missing_field("overtime_hours"))?,
                days: self.days.ok_or_else(|| BuildError::missing_field("days"))?,
                regular_rate: self.regular_rate,
                straight_time_earnings: self.straight_time_earnings,
            },
        )
    }
}
