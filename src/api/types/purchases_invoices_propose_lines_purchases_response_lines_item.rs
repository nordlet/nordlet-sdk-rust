pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesProposeLinesPurchasesResponseLinesItem {
    #[serde(rename = "accountCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_code: Option<String>,
    #[serde(rename = "accountReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_reason: Option<String>,
    #[serde(rename = "vatClassifierCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_classifier_code: Option<String>,
    #[serde(rename = "vatReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_reason: Option<String>,
    #[serde(rename = "vatCandidates")]
    #[serde(default)]
    pub vat_candidates: Vec<String>,
}

impl InvoicesProposeLinesPurchasesResponseLinesItem {
    pub fn builder() -> InvoicesProposeLinesPurchasesResponseLinesItemBuilder {
        <InvoicesProposeLinesPurchasesResponseLinesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesProposeLinesPurchasesResponseLinesItemBuilder {
    account_code: Option<String>,
    account_reason: Option<String>,
    vat_classifier_code: Option<String>,
    vat_reason: Option<String>,
    vat_candidates: Option<Vec<String>>,
}

impl InvoicesProposeLinesPurchasesResponseLinesItemBuilder {
    pub fn account_code(mut self, value: impl Into<String>) -> Self {
        self.account_code = Some(value.into());
        self
    }

    pub fn account_reason(mut self, value: impl Into<String>) -> Self {
        self.account_reason = Some(value.into());
        self
    }

    pub fn vat_classifier_code(mut self, value: impl Into<String>) -> Self {
        self.vat_classifier_code = Some(value.into());
        self
    }

    pub fn vat_reason(mut self, value: impl Into<String>) -> Self {
        self.vat_reason = Some(value.into());
        self
    }

    pub fn vat_candidates(mut self, value: Vec<String>) -> Self {
        self.vat_candidates = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesProposeLinesPurchasesResponseLinesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`vat_candidates`](InvoicesProposeLinesPurchasesResponseLinesItemBuilder::vat_candidates)
    pub fn build(self) -> Result<InvoicesProposeLinesPurchasesResponseLinesItem, BuildError> {
        Ok(InvoicesProposeLinesPurchasesResponseLinesItem {
            account_code: self.account_code,
            account_reason: self.account_reason,
            vat_classifier_code: self.vat_classifier_code,
            vat_reason: self.vat_reason,
            vat_candidates: self
                .vat_candidates
                .ok_or_else(|| BuildError::missing_field("vat_candidates"))?,
        })
    }
}
