pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbP11DItemsDeleteDeclarationsRequest {
    #[serde(default)]
    pub id: String,
}

impl GbP11DItemsDeleteDeclarationsRequest {
    pub fn builder() -> GbP11DItemsDeleteDeclarationsRequestBuilder {
        <GbP11DItemsDeleteDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP11DItemsDeleteDeclarationsRequestBuilder {
    id: Option<String>,
}

impl GbP11DItemsDeleteDeclarationsRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GbP11DItemsDeleteDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](GbP11DItemsDeleteDeclarationsRequestBuilder::id)
    pub fn build(self) -> Result<GbP11DItemsDeleteDeclarationsRequest, BuildError> {
        Ok(GbP11DItemsDeleteDeclarationsRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
