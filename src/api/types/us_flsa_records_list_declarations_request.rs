pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsFlsaRecordsListDeclarationsRequest {
    #[serde(default)]
    pub from: NaiveDate,
    #[serde(default)]
    pub to: NaiveDate,
    #[serde(rename = "employeeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_id: Option<String>,
}

impl UsFlsaRecordsListDeclarationsRequest {
    pub fn builder() -> UsFlsaRecordsListDeclarationsRequestBuilder {
        <UsFlsaRecordsListDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsFlsaRecordsListDeclarationsRequestBuilder {
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    employee_id: Option<String>,
}

impl UsFlsaRecordsListDeclarationsRequestBuilder {
    pub fn from(mut self, value: NaiveDate) -> Self {
        self.from = Some(value);
        self
    }

    pub fn to(mut self, value: NaiveDate) -> Self {
        self.to = Some(value);
        self
    }

    pub fn employee_id(mut self, value: impl Into<String>) -> Self {
        self.employee_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsFlsaRecordsListDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from`](UsFlsaRecordsListDeclarationsRequestBuilder::from)
    /// - [`to`](UsFlsaRecordsListDeclarationsRequestBuilder::to)
    pub fn build(self) -> Result<UsFlsaRecordsListDeclarationsRequest, BuildError> {
        Ok(UsFlsaRecordsListDeclarationsRequest {
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            employee_id: self.employee_id,
        })
    }
}
