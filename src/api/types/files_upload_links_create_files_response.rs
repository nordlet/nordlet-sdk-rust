pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UploadLinksCreateFilesResponse {
    #[serde(default)]
    pub url: String,
    #[serde(rename = "fileId")]
    #[serde(default)]
    pub file_id: String,
    #[serde(rename = "storageKey")]
    #[serde(default)]
    pub storage_key: String,
    #[serde(rename = "expiresAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub expires_at: DateTime<FixedOffset>,
}

impl UploadLinksCreateFilesResponse {
    pub fn builder() -> UploadLinksCreateFilesResponseBuilder {
        <UploadLinksCreateFilesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UploadLinksCreateFilesResponseBuilder {
    url: Option<String>,
    file_id: Option<String>,
    storage_key: Option<String>,
    expires_at: Option<DateTime<FixedOffset>>,
}

impl UploadLinksCreateFilesResponseBuilder {
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn file_id(mut self, value: impl Into<String>) -> Self {
        self.file_id = Some(value.into());
        self
    }

    pub fn storage_key(mut self, value: impl Into<String>) -> Self {
        self.storage_key = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UploadLinksCreateFilesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`url`](UploadLinksCreateFilesResponseBuilder::url)
    /// - [`file_id`](UploadLinksCreateFilesResponseBuilder::file_id)
    /// - [`storage_key`](UploadLinksCreateFilesResponseBuilder::storage_key)
    /// - [`expires_at`](UploadLinksCreateFilesResponseBuilder::expires_at)
    pub fn build(self) -> Result<UploadLinksCreateFilesResponse, BuildError> {
        Ok(UploadLinksCreateFilesResponse {
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            file_id: self
                .file_id
                .ok_or_else(|| BuildError::missing_field("file_id"))?,
            storage_key: self
                .storage_key
                .ok_or_else(|| BuildError::missing_field("storage_key"))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
        })
    }
}
