pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IeRtdGenerateDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
}

impl IeRtdGenerateDeclarationsRequest {
    pub fn builder() -> IeRtdGenerateDeclarationsRequestBuilder {
        <IeRtdGenerateDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IeRtdGenerateDeclarationsRequestBuilder {
    year: Option<i64>,
}

impl IeRtdGenerateDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`IeRtdGenerateDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](IeRtdGenerateDeclarationsRequestBuilder::year)
    pub fn build(self) -> Result<IeRtdGenerateDeclarationsRequest, BuildError> {
        Ok(IeRtdGenerateDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
        })
    }
}
