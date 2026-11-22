pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Us1099NecListDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
}

impl Us1099NecListDeclarationsRequest {
    pub fn builder() -> Us1099NecListDeclarationsRequestBuilder {
        <Us1099NecListDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Us1099NecListDeclarationsRequestBuilder {
    year: Option<i64>,
}

impl Us1099NecListDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Us1099NecListDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](Us1099NecListDeclarationsRequestBuilder::year)
    pub fn build(self) -> Result<Us1099NecListDeclarationsRequest, BuildError> {
        Ok(Us1099NecListDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
        })
    }
}
