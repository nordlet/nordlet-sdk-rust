pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesZugferdPdfSalesRequest {
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<InvoicesZugferdPdfSalesRequestLocale>,
}

impl InvoicesZugferdPdfSalesRequest {
    pub fn builder() -> InvoicesZugferdPdfSalesRequestBuilder {
        <InvoicesZugferdPdfSalesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesZugferdPdfSalesRequestBuilder {
    id: Option<String>,
    locale: Option<InvoicesZugferdPdfSalesRequestLocale>,
}

impl InvoicesZugferdPdfSalesRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn locale(mut self, value: InvoicesZugferdPdfSalesRequestLocale) -> Self {
        self.locale = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesZugferdPdfSalesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](InvoicesZugferdPdfSalesRequestBuilder::id)
    pub fn build(self) -> Result<InvoicesZugferdPdfSalesRequest, BuildError> {
        Ok(InvoicesZugferdPdfSalesRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            locale: self.locale,
        })
    }
}
