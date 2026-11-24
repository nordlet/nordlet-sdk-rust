pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesProposeLinesPurchasesResponse {
    #[serde(default)]
    pub lines: Vec<InvoicesProposeLinesPurchasesResponseLinesItem>,
}

impl InvoicesProposeLinesPurchasesResponse {
    pub fn builder() -> InvoicesProposeLinesPurchasesResponseBuilder {
        <InvoicesProposeLinesPurchasesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesProposeLinesPurchasesResponseBuilder {
    lines: Option<Vec<InvoicesProposeLinesPurchasesResponseLinesItem>>,
}

impl InvoicesProposeLinesPurchasesResponseBuilder {
    pub fn lines(mut self, value: Vec<InvoicesProposeLinesPurchasesResponseLinesItem>) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesProposeLinesPurchasesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lines`](InvoicesProposeLinesPurchasesResponseBuilder::lines)
    pub fn build(self) -> Result<InvoicesProposeLinesPurchasesResponse, BuildError> {
        Ok(InvoicesProposeLinesPurchasesResponse {
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
        })
    }
}
