pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItInailAutoliquidazioneF24DeclarationsResponse {
    #[serde(rename = "fileName")]
    #[serde(default)]
    pub file_name: String,
    #[serde(rename = "contentType")]
    #[serde(default)]
    pub content_type: String,
    #[serde(default)]
    pub data: String,
    #[serde(default)]
    pub total: String,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl ItInailAutoliquidazioneF24DeclarationsResponse {
    pub fn builder() -> ItInailAutoliquidazioneF24DeclarationsResponseBuilder {
        <ItInailAutoliquidazioneF24DeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItInailAutoliquidazioneF24DeclarationsResponseBuilder {
    file_name: Option<String>,
    content_type: Option<String>,
    data: Option<String>,
    total: Option<String>,
    warnings: Option<Vec<String>>,
}

impl ItInailAutoliquidazioneF24DeclarationsResponseBuilder {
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

    pub fn total(mut self, value: impl Into<String>) -> Self {
        self.total = Some(value.into());
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItInailAutoliquidazioneF24DeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`file_name`](ItInailAutoliquidazioneF24DeclarationsResponseBuilder::file_name)
    /// - [`content_type`](ItInailAutoliquidazioneF24DeclarationsResponseBuilder::content_type)
    /// - [`data`](ItInailAutoliquidazioneF24DeclarationsResponseBuilder::data)
    /// - [`total`](ItInailAutoliquidazioneF24DeclarationsResponseBuilder::total)
    /// - [`warnings`](ItInailAutoliquidazioneF24DeclarationsResponseBuilder::warnings)
    pub fn build(self) -> Result<ItInailAutoliquidazioneF24DeclarationsResponse, BuildError> {
        Ok(ItInailAutoliquidazioneF24DeclarationsResponse {
            file_name: self
                .file_name
                .ok_or_else(|| BuildError::missing_field("file_name"))?,
            content_type: self
                .content_type
                .ok_or_else(|| BuildError::missing_field("content_type"))?,
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
