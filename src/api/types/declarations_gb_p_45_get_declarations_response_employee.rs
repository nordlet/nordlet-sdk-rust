pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbP45GetDeclarationsResponseEmployee {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nino: Option<String>,
    #[serde(default)]
    pub surname: String,
    #[serde(rename = "firstNames")]
    #[serde(default)]
    pub first_names: String,
    #[serde(rename = "leavingDate")]
    #[serde(default)]
    pub leaving_date: NaiveDate,
    #[serde(rename = "payrollNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payroll_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<GbP45GetDeclarationsResponseEmployeeGender>,
    #[serde(rename = "dateOfBirth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<String>,
    #[serde(default)]
    pub address: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postcode: Option<String>,
}

impl GbP45GetDeclarationsResponseEmployee {
    pub fn builder() -> GbP45GetDeclarationsResponseEmployeeBuilder {
        <GbP45GetDeclarationsResponseEmployeeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP45GetDeclarationsResponseEmployeeBuilder {
    nino: Option<String>,
    surname: Option<String>,
    first_names: Option<String>,
    leaving_date: Option<NaiveDate>,
    payroll_number: Option<String>,
    gender: Option<GbP45GetDeclarationsResponseEmployeeGender>,
    date_of_birth: Option<String>,
    address: Option<Vec<String>>,
    postcode: Option<String>,
}

impl GbP45GetDeclarationsResponseEmployeeBuilder {
    pub fn nino(mut self, value: impl Into<String>) -> Self {
        self.nino = Some(value.into());
        self
    }

    pub fn surname(mut self, value: impl Into<String>) -> Self {
        self.surname = Some(value.into());
        self
    }

    pub fn first_names(mut self, value: impl Into<String>) -> Self {
        self.first_names = Some(value.into());
        self
    }

    pub fn leaving_date(mut self, value: NaiveDate) -> Self {
        self.leaving_date = Some(value);
        self
    }

    pub fn payroll_number(mut self, value: impl Into<String>) -> Self {
        self.payroll_number = Some(value.into());
        self
    }

    pub fn gender(mut self, value: GbP45GetDeclarationsResponseEmployeeGender) -> Self {
        self.gender = Some(value);
        self
    }

    pub fn date_of_birth(mut self, value: impl Into<String>) -> Self {
        self.date_of_birth = Some(value.into());
        self
    }

    pub fn address(mut self, value: Vec<String>) -> Self {
        self.address = Some(value);
        self
    }

    pub fn postcode(mut self, value: impl Into<String>) -> Self {
        self.postcode = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GbP45GetDeclarationsResponseEmployee`].
    /// This method will fail if any of the following fields are not set:
    /// - [`surname`](GbP45GetDeclarationsResponseEmployeeBuilder::surname)
    /// - [`first_names`](GbP45GetDeclarationsResponseEmployeeBuilder::first_names)
    /// - [`leaving_date`](GbP45GetDeclarationsResponseEmployeeBuilder::leaving_date)
    /// - [`address`](GbP45GetDeclarationsResponseEmployeeBuilder::address)
    pub fn build(self) -> Result<GbP45GetDeclarationsResponseEmployee, BuildError> {
        Ok(GbP45GetDeclarationsResponseEmployee {
            nino: self.nino,
            surname: self
                .surname
                .ok_or_else(|| BuildError::missing_field("surname"))?,
            first_names: self
                .first_names
                .ok_or_else(|| BuildError::missing_field("first_names"))?,
            leaving_date: self
                .leaving_date
                .ok_or_else(|| BuildError::missing_field("leaving_date"))?,
            payroll_number: self.payroll_number,
            gender: self.gender,
            date_of_birth: self.date_of_birth,
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            postcode: self.postcode,
        })
    }
}
