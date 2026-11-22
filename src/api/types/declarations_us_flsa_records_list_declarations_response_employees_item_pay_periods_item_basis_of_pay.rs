pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPay {
    #[serde(rename = "salaryType")]
    #[serde(default)]
    pub salary_type: String,
    #[serde(default)]
    pub rate: String,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPay {
    pub fn builder(
    ) -> UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPayBuilder {
        <UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPayBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPayBuilder {
    salary_type: Option<String>,
    rate: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPayBuilder {
    pub fn salary_type(mut self, value: impl Into<String>) -> Self {
        self.salary_type = Some(value.into());
        self
    }

    pub fn rate(mut self, value: impl Into<String>) -> Self {
        self.rate = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPay`].
    /// This method will fail if any of the following fields are not set:
    /// - [`salary_type`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPayBuilder::salary_type)
    /// - [`rate`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPayBuilder::rate)
    pub fn build(
        self,
    ) -> Result<
        UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPay,
        BuildError,
    > {
        Ok(
            UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemBasisOfPay {
                salary_type: self
                    .salary_type
                    .ok_or_else(|| BuildError::missing_field("salary_type"))?,
                rate: self.rate.ok_or_else(|| BuildError::missing_field("rate"))?,
            },
        )
    }
}
