pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItem {
    #[serde(default)]
    pub date: NaiveDate,
    #[serde(default)]
    pub hours: String,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItem {
    pub fn builder(
    ) -> UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItemBuilder {
        <UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItemBuilder {
    date: Option<NaiveDate>,
    hours: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItemBuilder {
    pub fn date(mut self, value: NaiveDate) -> Self {
        self.date = Some(value);
        self
    }

    pub fn hours(mut self, value: impl Into<String>) -> Self {
        self.hours = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`date`](UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItemBuilder::date)
    /// - [`hours`](UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItemBuilder::hours)
    pub fn build(
        self,
    ) -> Result<UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItem, BuildError>
    {
        Ok(
            UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweeksItemDaysItem {
                date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
                hours: self
                    .hours
                    .ok_or_else(|| BuildError::missing_field("hours"))?,
            },
        )
    }
}
