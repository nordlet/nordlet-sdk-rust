pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SaftNoReportsResponse {
    #[serde(rename = "fileName")]
    #[serde(default)]
    pub file_name: String,
    #[serde(rename = "contentType")]
    #[serde(default)]
    pub content_type: String,
    #[serde(default)]
    pub data: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl SaftNoReportsResponse {
    pub fn builder() -> SaftNoReportsResponseBuilder {
        <SaftNoReportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SaftNoReportsResponseBuilder {
    file_name: Option<String>,
    content_type: Option<String>,
    data: Option<String>,
    version: Option<String>,
    source: Option<String>,
    warnings: Option<Vec<String>>,
}

impl SaftNoReportsResponseBuilder {
    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    pub fn content_type(mut self, value: impl Into<String>) -> Self {
        self.content_type = Some(value.into());
        self
    }

    pub fn data(mut self, value: impl Into<String>) -> Self {
        self.data = Some(value.into());
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SaftNoReportsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`file_name`](SaftNoReportsResponseBuilder::file_name)
    /// - [`content_type`](SaftNoReportsResponseBuilder::content_type)
    /// - [`data`](SaftNoReportsResponseBuilder::data)
    /// - [`version`](SaftNoReportsResponseBuilder::version)
    /// - [`source`](SaftNoReportsResponseBuilder::source)
    /// - [`warnings`](SaftNoReportsResponseBuilder::warnings)
    pub fn build(self) -> Result<SaftNoReportsResponse, BuildError> {
        Ok(SaftNoReportsResponse {
            file_name: self
                .file_name
                .ok_or_else(|| BuildError::missing_field("file_name"))?,
            content_type: self
                .content_type
                .ok_or_else(|| BuildError::missing_field("content_type"))?,
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            version: self
                .version
                .ok_or_else(|| BuildError::missing_field("version"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
