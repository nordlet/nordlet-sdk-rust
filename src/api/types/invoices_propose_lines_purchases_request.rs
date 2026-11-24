pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesProposeLinesPurchasesRequest {
    #[serde(rename = "partnerId")]
    #[serde(default)]
    pub partner_id: String,
    #[serde(rename = "documentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_date: Option<NaiveDate>,
    #[serde(default)]
    pub lines: Vec<InvoicesProposeLinesPurchasesRequestLinesItem>,
}

impl InvoicesProposeLinesPurchasesRequest {
    pub fn builder() -> InvoicesProposeLinesPurchasesRequestBuilder {
        <InvoicesProposeLinesPurchasesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesProposeLinesPurchasesRequestBuilder {
    partner_id: Option<String>,
    document_date: Option<NaiveDate>,
    lines: Option<Vec<InvoicesProposeLinesPurchasesRequestLinesItem>>,
}

impl InvoicesProposeLinesPurchasesRequestBuilder {
    pub fn partner_id(mut self, value: impl Into<String>) -> Self {
        self.partner_id = Some(value.into());
        self
    }

    pub fn document_date(mut self, value: NaiveDate) -> Self {
        self.document_date = Some(value);
        self
    }

    pub fn lines(mut self, value: Vec<InvoicesProposeLinesPurchasesRequestLinesItem>) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesProposeLinesPurchasesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`partner_id`](InvoicesProposeLinesPurchasesRequestBuilder::partner_id)
    /// - [`lines`](InvoicesProposeLinesPurchasesRequestBuilder::lines)
    pub fn build(self) -> Result<InvoicesProposeLinesPurchasesRequest, BuildError> {
        Ok(InvoicesProposeLinesPurchasesRequest {
            partner_id: self
                .partner_id
                .ok_or_else(|| BuildError::missing_field("partner_id"))?,
            document_date: self.document_date,
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
        })
    }
}
