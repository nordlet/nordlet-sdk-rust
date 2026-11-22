pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsDeUnemploymentGetDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub quarter: i64,
    #[serde(rename = "approvedCredit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approved_credit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penalty: Option<String>,
}

impl UsDeUnemploymentGetDeclarationsRequest {
    pub fn builder() -> UsDeUnemploymentGetDeclarationsRequestBuilder {
        <UsDeUnemploymentGetDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsDeUnemploymentGetDeclarationsRequestBuilder {
    year: Option<i64>,
    quarter: Option<i64>,
    approved_credit: Option<String>,
    interest: Option<String>,
    penalty: Option<String>,
}

impl UsDeUnemploymentGetDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn quarter(mut self, value: i64) -> Self {
        self.quarter = Some(value);
        self
    }

    pub fn approved_credit(mut self, value: impl Into<String>) -> Self {
        self.approved_credit = Some(value.into());
        self
    }

    pub fn interest(mut self, value: impl Into<String>) -> Self {
        self.interest = Some(value.into());
        self
    }

    pub fn penalty(mut self, value: impl Into<String>) -> Self {
        self.penalty = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsDeUnemploymentGetDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](UsDeUnemploymentGetDeclarationsRequestBuilder::year)
    /// - [`quarter`](UsDeUnemploymentGetDeclarationsRequestBuilder::quarter)
    pub fn build(self) -> Result<UsDeUnemploymentGetDeclarationsRequest, BuildError> {
        Ok(UsDeUnemploymentGetDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            quarter: self
                .quarter
                .ok_or_else(|| BuildError::missing_field("quarter"))?,
            approved_credit: self.approved_credit,
            interest: self.interest,
            penalty: self.penalty,
        })
    }
}
