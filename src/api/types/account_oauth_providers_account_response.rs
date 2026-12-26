pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OauthProvidersAccountResponse {
    #[serde(default)]
    pub google: bool,
    #[serde(default)]
    pub github: bool,
}

impl OauthProvidersAccountResponse {
    pub fn builder() -> OauthProvidersAccountResponseBuilder {
        <OauthProvidersAccountResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OauthProvidersAccountResponseBuilder {
    google: Option<bool>,
    github: Option<bool>,
}

impl OauthProvidersAccountResponseBuilder {
    pub fn google(mut self, value: bool) -> Self {
        self.google = Some(value);
        self
    }

    pub fn github(mut self, value: bool) -> Self {
        self.github = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OauthProvidersAccountResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`google`](OauthProvidersAccountResponseBuilder::google)
    /// - [`github`](OauthProvidersAccountResponseBuilder::github)
    pub fn build(self) -> Result<OauthProvidersAccountResponse, BuildError> {
        Ok(OauthProvidersAccountResponse {
            google: self
                .google
                .ok_or_else(|| BuildError::missing_field("google"))?,
            github: self
                .github
                .ok_or_else(|| BuildError::missing_field("github"))?,
        })
    }
}
