pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsFlsaRecordsListDeclarationsResponse {
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub employees: Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItem>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub source: String,
}

impl UsFlsaRecordsListDeclarationsResponse {
    pub fn builder() -> UsFlsaRecordsListDeclarationsResponseBuilder {
        <UsFlsaRecordsListDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsFlsaRecordsListDeclarationsResponseBuilder {
    from: Option<String>,
    to: Option<String>,
    employees: Option<Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItem>>,
    warnings: Option<Vec<String>>,
    source: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseBuilder {
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn employees(
        mut self,
        value: Vec<UsFlsaRecordsListDeclarationsResponseEmployeesItem>,
    ) -> Self {
        self.employees = Some(value);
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

    /// Consumes the builder and constructs a [`UsFlsaRecordsListDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from`](UsFlsaRecordsListDeclarationsResponseBuilder::from)
    /// - [`to`](UsFlsaRecordsListDeclarationsResponseBuilder::to)
    /// - [`employees`](UsFlsaRecordsListDeclarationsResponseBuilder::employees)
    /// - [`warnings`](UsFlsaRecordsListDeclarationsResponseBuilder::warnings)
    /// - [`source`](UsFlsaRecordsListDeclarationsResponseBuilder::source)
    pub fn build(self) -> Result<UsFlsaRecordsListDeclarationsResponse, BuildError> {
        Ok(UsFlsaRecordsListDeclarationsResponse {
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            employees: self
                .employees
                .ok_or_else(|| BuildError::missing_field("employees"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
