pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GbP11DItemsListDeclarationsResponse {
    #[serde(default)]
    pub items: Vec<GbP11DItemsListDeclarationsResponseItemsItem>,
}

impl GbP11DItemsListDeclarationsResponse {
    pub fn builder() -> GbP11DItemsListDeclarationsResponseBuilder {
        <GbP11DItemsListDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP11DItemsListDeclarationsResponseBuilder {
    items: Option<Vec<GbP11DItemsListDeclarationsResponseItemsItem>>,
}

impl GbP11DItemsListDeclarationsResponseBuilder {
    pub fn items(mut self, value: Vec<GbP11DItemsListDeclarationsResponseItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GbP11DItemsListDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`items`](GbP11DItemsListDeclarationsResponseBuilder::items)
    pub fn build(self) -> Result<GbP11DItemsListDeclarationsResponse, BuildError> {
        Ok(GbP11DItemsListDeclarationsResponse {
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
