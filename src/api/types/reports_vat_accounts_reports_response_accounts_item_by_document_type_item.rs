pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VatAccountsReportsResponseAccountsItemByDocumentTypeItem {
    #[serde(rename = "documentType")]
    #[serde(default)]
    pub document_type: String,
    #[serde(default)]
    pub debit: String,
    #[serde(default)]
    pub credit: String,
    #[serde(default)]
    pub transactions: i64,
}

impl VatAccountsReportsResponseAccountsItemByDocumentTypeItem {
    pub fn builder() -> VatAccountsReportsResponseAccountsItemByDocumentTypeItemBuilder {
        <VatAccountsReportsResponseAccountsItemByDocumentTypeItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VatAccountsReportsResponseAccountsItemByDocumentTypeItemBuilder {
    document_type: Option<String>,
    debit: Option<String>,
    credit: Option<String>,
    transactions: Option<i64>,
}

impl VatAccountsReportsResponseAccountsItemByDocumentTypeItemBuilder {
    pub fn document_type(mut self, value: impl Into<String>) -> Self {
        self.document_type = Some(value.into());
        self
    }

    pub fn debit(mut self, value: impl Into<String>) -> Self {
        self.debit = Some(value.into());
        self
    }

    pub fn credit(mut self, value: impl Into<String>) -> Self {
        self.credit = Some(value.into());
        self
    }

    pub fn transactions(mut self, value: i64) -> Self {
        self.transactions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`VatAccountsReportsResponseAccountsItemByDocumentTypeItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`document_type`](VatAccountsReportsResponseAccountsItemByDocumentTypeItemBuilder::document_type)
    /// - [`debit`](VatAccountsReportsResponseAccountsItemByDocumentTypeItemBuilder::debit)
    /// - [`credit`](VatAccountsReportsResponseAccountsItemByDocumentTypeItemBuilder::credit)
    /// - [`transactions`](VatAccountsReportsResponseAccountsItemByDocumentTypeItemBuilder::transactions)
    pub fn build(
        self,
    ) -> Result<VatAccountsReportsResponseAccountsItemByDocumentTypeItem, BuildError> {
        Ok(VatAccountsReportsResponseAccountsItemByDocumentTypeItem {
            document_type: self
                .document_type
                .ok_or_else(|| BuildError::missing_field("document_type"))?,
            debit: self
                .debit
                .ok_or_else(|| BuildError::missing_field("debit"))?,
            credit: self
                .credit
                .ok_or_else(|| BuildError::missing_field("credit"))?,
            transactions: self
                .transactions
                .ok_or_else(|| BuildError::missing_field("transactions"))?,
        })
    }
}
