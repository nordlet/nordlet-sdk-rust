pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbP11DItemsDeleteDeclarationsResponse {
    #[serde(default)]
    pub ok: bool,
}

impl GbP11DItemsDeleteDeclarationsResponse {
    pub fn builder() -> GbP11DItemsDeleteDeclarationsResponseBuilder {
        <GbP11DItemsDeleteDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP11DItemsDeleteDeclarationsResponseBuilder {
    ok: Option<bool>,
}

impl GbP11DItemsDeleteDeclarationsResponseBuilder {
    pub fn ok(mut self, value: bool) -> Self {
        self.ok = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GbP11DItemsDeleteDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ok`](GbP11DItemsDeleteDeclarationsResponseBuilder::ok)
    pub fn build(self) -> Result<GbP11DItemsDeleteDeclarationsResponse, BuildError> {
        Ok(GbP11DItemsDeleteDeclarationsResponse {
            ok: self.ok.ok_or_else(|| BuildError::missing_field("ok"))?,
        })
    }
}
