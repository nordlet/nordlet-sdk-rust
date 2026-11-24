pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UploadLinksCreateFilesRequest {
    #[serde(default)]
    pub entity: String,
    #[serde(rename = "entityId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<String>,
    #[serde(rename = "fileName")]
    #[serde(default)]
    pub file_name: String,
    #[serde(rename = "mimeType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(rename = "expiresInMinutes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in_minutes: Option<i64>,
}

impl UploadLinksCreateFilesRequest {
    pub fn builder() -> UploadLinksCreateFilesRequestBuilder {
        <UploadLinksCreateFilesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UploadLinksCreateFilesRequestBuilder {
    entity: Option<String>,
    entity_id: Option<String>,
    file_name: Option<String>,
    mime_type: Option<String>,
    expires_in_minutes: Option<i64>,
}

impl UploadLinksCreateFilesRequestBuilder {
    pub fn entity(mut self, value: impl Into<String>) -> Self {
        self.entity = Some(value.into());
        self
    }

    pub fn entity_id(mut self, value: impl Into<String>) -> Self {
        self.entity_id = Some(value.into());
        self
    }

    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    pub fn expires_in_minutes(mut self, value: i64) -> Self {
        self.expires_in_minutes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UploadLinksCreateFilesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`entity`](UploadLinksCreateFilesRequestBuilder::entity)
    /// - [`file_name`](UploadLinksCreateFilesRequestBuilder::file_name)
    pub fn build(self) -> Result<UploadLinksCreateFilesRequest, BuildError> {
        Ok(UploadLinksCreateFilesRequest {
            entity: self
                .entity
                .ok_or_else(|| BuildError::missing_field("entity"))?,
            entity_id: self.entity_id,
            file_name: self
                .file_name
                .ok_or_else(|| BuildError::missing_field("file_name"))?,
            mime_type: self.mime_type,
            expires_in_minutes: self.expires_in_minutes,
        })
    }
}
