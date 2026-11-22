pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsIncomeTaxReturnGetDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
}

impl UsIncomeTaxReturnGetDeclarationsRequest {
    pub fn builder() -> UsIncomeTaxReturnGetDeclarationsRequestBuilder {
        <UsIncomeTaxReturnGetDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsIncomeTaxReturnGetDeclarationsRequestBuilder {
    year: Option<i64>,
}

impl UsIncomeTaxReturnGetDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsIncomeTaxReturnGetDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](UsIncomeTaxReturnGetDeclarationsRequestBuilder::year)
    pub fn build(self) -> Result<UsIncomeTaxReturnGetDeclarationsRequest, BuildError> {
        Ok(UsIncomeTaxReturnGetDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
        })
    }
}
