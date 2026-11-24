pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesZugferdPdfSalesResponse {
    #[serde(rename = "fileName")]
    #[serde(default)]
    pub file_name: String,
    #[serde(rename = "contentType")]
    #[serde(default)]
    pub content_type: String,
    #[serde(default)]
    pub data: String,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl InvoicesZugferdPdfSalesResponse {
    pub fn builder() -> InvoicesZugferdPdfSalesResponseBuilder {
        <InvoicesZugferdPdfSalesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesZugferdPdfSalesResponseBuilder {
    file_name: Option<String>,
    content_type: Option<String>,
    data: Option<String>,
    warnings: Option<Vec<String>>,
}

impl InvoicesZugferdPdfSalesResponseBuilder {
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

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesZugferdPdfSalesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`file_name`](InvoicesZugferdPdfSalesResponseBuilder::file_name)
    /// - [`content_type`](InvoicesZugferdPdfSalesResponseBuilder::content_type)
    /// - [`data`](InvoicesZugferdPdfSalesResponseBuilder::data)
    /// - [`warnings`](InvoicesZugferdPdfSalesResponseBuilder::warnings)
    pub fn build(self) -> Result<InvoicesZugferdPdfSalesResponse, BuildError> {
        Ok(InvoicesZugferdPdfSalesResponse {
            file_name: self
                .file_name
                .ok_or_else(|| BuildError::missing_field("file_name"))?,
            content_type: self
                .content_type
                .ok_or_else(|| BuildError::missing_field("content_type"))?,
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
