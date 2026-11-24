pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VatAccountsReportsResponseDocuments {
    #[serde(rename = "outputVat")]
    #[serde(default)]
    pub output_vat: String,
    #[serde(rename = "ossVat")]
    #[serde(default)]
    pub oss_vat: String,
    #[serde(rename = "selfAssessedVat")]
    #[serde(default)]
    pub self_assessed_vat: String,
    #[serde(rename = "deductibleVat")]
    #[serde(default)]
    pub deductible_vat: String,
}

impl VatAccountsReportsResponseDocuments {
    pub fn builder() -> VatAccountsReportsResponseDocumentsBuilder {
        <VatAccountsReportsResponseDocumentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VatAccountsReportsResponseDocumentsBuilder {
    output_vat: Option<String>,
    oss_vat: Option<String>,
    self_assessed_vat: Option<String>,
    deductible_vat: Option<String>,
}

impl VatAccountsReportsResponseDocumentsBuilder {
    pub fn output_vat(mut self, value: impl Into<String>) -> Self {
        self.output_vat = Some(value.into());
        self
    }

    pub fn oss_vat(mut self, value: impl Into<String>) -> Self {
        self.oss_vat = Some(value.into());
        self
    }

    pub fn self_assessed_vat(mut self, value: impl Into<String>) -> Self {
        self.self_assessed_vat = Some(value.into());
        self
    }

    pub fn deductible_vat(mut self, value: impl Into<String>) -> Self {
        self.deductible_vat = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`VatAccountsReportsResponseDocuments`].
    /// This method will fail if any of the following fields are not set:
    /// - [`output_vat`](VatAccountsReportsResponseDocumentsBuilder::output_vat)
    /// - [`oss_vat`](VatAccountsReportsResponseDocumentsBuilder::oss_vat)
    /// - [`self_assessed_vat`](VatAccountsReportsResponseDocumentsBuilder::self_assessed_vat)
    /// - [`deductible_vat`](VatAccountsReportsResponseDocumentsBuilder::deductible_vat)
    pub fn build(self) -> Result<VatAccountsReportsResponseDocuments, BuildError> {
        Ok(VatAccountsReportsResponseDocuments {
            output_vat: self
                .output_vat
                .ok_or_else(|| BuildError::missing_field("output_vat"))?,
            oss_vat: self
                .oss_vat
                .ok_or_else(|| BuildError::missing_field("oss_vat"))?,
            self_assessed_vat: self
                .self_assessed_vat
                .ok_or_else(|| BuildError::missing_field("self_assessed_vat"))?,
            deductible_vat: self
                .deductible_vat
                .ok_or_else(|| BuildError::missing_field("deductible_vat"))?,
        })
    }
}
