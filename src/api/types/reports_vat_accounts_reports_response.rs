pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VatAccountsReportsResponse {
    #[serde(rename = "fromDate")]
    #[serde(default)]
    pub from_date: NaiveDate,
    #[serde(rename = "toDate")]
    #[serde(default)]
    pub to_date: NaiveDate,
    #[serde(default)]
    pub accounts: Vec<VatAccountsReportsResponseAccountsItem>,
    #[serde(default)]
    pub documents: VatAccountsReportsResponseDocuments,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl VatAccountsReportsResponse {
    pub fn builder() -> VatAccountsReportsResponseBuilder {
        <VatAccountsReportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VatAccountsReportsResponseBuilder {
    from_date: Option<NaiveDate>,
    to_date: Option<NaiveDate>,
    accounts: Option<Vec<VatAccountsReportsResponseAccountsItem>>,
    documents: Option<VatAccountsReportsResponseDocuments>,
    warnings: Option<Vec<String>>,
}

impl VatAccountsReportsResponseBuilder {
    pub fn from_date(mut self, value: NaiveDate) -> Self {
        self.from_date = Some(value);
        self
    }

    pub fn to_date(mut self, value: NaiveDate) -> Self {
        self.to_date = Some(value);
        self
    }

    pub fn accounts(mut self, value: Vec<VatAccountsReportsResponseAccountsItem>) -> Self {
        self.accounts = Some(value);
        self
    }

    pub fn documents(mut self, value: VatAccountsReportsResponseDocuments) -> Self {
        self.documents = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`VatAccountsReportsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from_date`](VatAccountsReportsResponseBuilder::from_date)
    /// - [`to_date`](VatAccountsReportsResponseBuilder::to_date)
    /// - [`accounts`](VatAccountsReportsResponseBuilder::accounts)
    /// - [`documents`](VatAccountsReportsResponseBuilder::documents)
    /// - [`warnings`](VatAccountsReportsResponseBuilder::warnings)
    pub fn build(self) -> Result<VatAccountsReportsResponse, BuildError> {
        Ok(VatAccountsReportsResponse {
            from_date: self
                .from_date
                .ok_or_else(|| BuildError::missing_field("from_date"))?,
            to_date: self
                .to_date
                .ok_or_else(|| BuildError::missing_field("to_date"))?,
            accounts: self
                .accounts
                .ok_or_else(|| BuildError::missing_field("accounts"))?,
            documents: self
                .documents
                .ok_or_else(|| BuildError::missing_field("documents"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
