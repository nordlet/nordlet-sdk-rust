pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbReturnFactsGetDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
}

impl GbReturnFactsGetDeclarationsRequest {
    pub fn builder() -> GbReturnFactsGetDeclarationsRequestBuilder {
        <GbReturnFactsGetDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbReturnFactsGetDeclarationsRequestBuilder {
    year: Option<i64>,
}

impl GbReturnFactsGetDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GbReturnFactsGetDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](GbReturnFactsGetDeclarationsRequestBuilder::year)
    pub fn build(self) -> Result<GbReturnFactsGetDeclarationsRequest, BuildError> {
        Ok(GbReturnFactsGetDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
        })
    }
}
