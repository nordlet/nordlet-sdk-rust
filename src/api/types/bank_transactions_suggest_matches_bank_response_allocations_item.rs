pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TransactionsSuggestMatchesBankResponseAllocationsItem {
    #[serde(rename = "documentType")]
    pub document_type: TransactionsSuggestMatchesBankResponseAllocationsItemDocumentType,
    #[serde(rename = "documentId")]
    #[serde(default)]
    pub document_id: String,
    #[serde(default)]
    pub number: String,
    #[serde(default)]
    pub amount: String,
}

impl TransactionsSuggestMatchesBankResponseAllocationsItem {
    pub fn builder() -> TransactionsSuggestMatchesBankResponseAllocationsItemBuilder {
        <TransactionsSuggestMatchesBankResponseAllocationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransactionsSuggestMatchesBankResponseAllocationsItemBuilder {
    document_type: Option<TransactionsSuggestMatchesBankResponseAllocationsItemDocumentType>,
    document_id: Option<String>,
    number: Option<String>,
    amount: Option<String>,
}

impl TransactionsSuggestMatchesBankResponseAllocationsItemBuilder {
    pub fn document_type(
        mut self,
        value: TransactionsSuggestMatchesBankResponseAllocationsItemDocumentType,
    ) -> Self {
        self.document_type = Some(value);
        self
    }

    pub fn document_id(mut self, value: impl Into<String>) -> Self {
        self.document_id = Some(value.into());
        self
    }

    pub fn number(mut self, value: impl Into<String>) -> Self {
        self.number = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TransactionsSuggestMatchesBankResponseAllocationsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`document_type`](TransactionsSuggestMatchesBankResponseAllocationsItemBuilder::document_type)
    /// - [`document_id`](TransactionsSuggestMatchesBankResponseAllocationsItemBuilder::document_id)
    /// - [`number`](TransactionsSuggestMatchesBankResponseAllocationsItemBuilder::number)
    /// - [`amount`](TransactionsSuggestMatchesBankResponseAllocationsItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<TransactionsSuggestMatchesBankResponseAllocationsItem, BuildError> {
        Ok(TransactionsSuggestMatchesBankResponseAllocationsItem {
            document_type: self
                .document_type
                .ok_or_else(|| BuildError::missing_field("document_type"))?,
            document_id: self
                .document_id
                .ok_or_else(|| BuildError::missing_field("document_id"))?,
            number: self
                .number
                .ok_or_else(|| BuildError::missing_field("number"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
