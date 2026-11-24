pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MtFs7GenerateDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
}

impl MtFs7GenerateDeclarationsRequest {
    pub fn builder() -> MtFs7GenerateDeclarationsRequestBuilder {
        <MtFs7GenerateDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MtFs7GenerateDeclarationsRequestBuilder {
    year: Option<i64>,
}

impl MtFs7GenerateDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MtFs7GenerateDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](MtFs7GenerateDeclarationsRequestBuilder::year)
    pub fn build(self) -> Result<MtFs7GenerateDeclarationsRequest, BuildError> {
        Ok(MtFs7GenerateDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
        })
    }
}
