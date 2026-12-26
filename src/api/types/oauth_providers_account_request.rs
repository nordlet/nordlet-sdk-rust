pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OauthProvidersAccountRequest {}

impl OauthProvidersAccountRequest {
    pub fn builder() -> OauthProvidersAccountRequestBuilder {
        <OauthProvidersAccountRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OauthProvidersAccountRequestBuilder {}

impl OauthProvidersAccountRequestBuilder {
    /// Consumes the builder and constructs a [`OauthProvidersAccountRequest`].
    pub fn build(self) -> Result<OauthProvidersAccountRequest, BuildError> {
        Ok(OauthProvidersAccountRequest {})
    }
}
