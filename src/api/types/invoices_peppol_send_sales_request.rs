pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesPeppolSendSalesRequest {
    #[serde(default)]
    pub id: String,
    /// The `sha256` that `sales/invoices/peppol-xml` returned for the approved file, as 64 hexadecimal characters
    #[serde(rename = "expectedSha256")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_sha256: Option<String>,
}

impl InvoicesPeppolSendSalesRequest {
    pub fn builder() -> InvoicesPeppolSendSalesRequestBuilder {
        <InvoicesPeppolSendSalesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesPeppolSendSalesRequestBuilder {
    id: Option<String>,
    expected_sha256: Option<String>,
}

impl InvoicesPeppolSendSalesRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn expected_sha256(mut self, value: impl Into<String>) -> Self {
        self.expected_sha256 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoicesPeppolSendSalesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](InvoicesPeppolSendSalesRequestBuilder::id)
    pub fn build(self) -> Result<InvoicesPeppolSendSalesRequest, BuildError> {
        Ok(InvoicesPeppolSendSalesRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            expected_sha256: self.expected_sha256,
        })
    }
}
