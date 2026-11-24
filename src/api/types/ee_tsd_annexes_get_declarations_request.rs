pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub month: i64,
}

impl EeTsdAnnexesGetDeclarationsRequest {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsRequestBuilder {
        <EeTsdAnnexesGetDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsRequestBuilder {
    year: Option<i64>,
    month: Option<i64>,
}

impl EeTsdAnnexesGetDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn month(mut self, value: i64) -> Self {
        self.month = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](EeTsdAnnexesGetDeclarationsRequestBuilder::year)
    /// - [`month`](EeTsdAnnexesGetDeclarationsRequestBuilder::month)
    pub fn build(self) -> Result<EeTsdAnnexesGetDeclarationsRequest, BuildError> {
        Ok(EeTsdAnnexesGetDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            month: self
                .month
                .ok_or_else(|| BuildError::missing_field("month"))?,
        })
    }
}
