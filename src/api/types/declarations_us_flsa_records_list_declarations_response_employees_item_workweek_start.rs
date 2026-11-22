pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStart {
    #[serde(default)]
    pub day: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStart {
    pub fn builder() -> UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStartBuilder {
        <UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStartBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStartBuilder {
    day: Option<String>,
    time: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStartBuilder {
    pub fn day(mut self, value: impl Into<String>) -> Self {
        self.day = Some(value.into());
        self
    }

    pub fn time(mut self, value: impl Into<String>) -> Self {
        self.time = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStart`].
    /// This method will fail if any of the following fields are not set:
    /// - [`day`](UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStartBuilder::day)
    pub fn build(
        self,
    ) -> Result<UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStart, BuildError> {
        Ok(
            UsFlsaRecordsListDeclarationsResponseEmployeesItemWorkweekStart {
                day: self.day.ok_or_else(|| BuildError::missing_field("day"))?,
                time: self.time,
            },
        )
    }
}
