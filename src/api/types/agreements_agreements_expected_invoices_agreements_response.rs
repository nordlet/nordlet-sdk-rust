pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgreementsExpectedInvoicesAgreementsResponse {
    #[serde(rename = "agreementId")]
    #[serde(default)]
    pub agreement_id: String,
    #[serde(default)]
    pub number: String,
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub periods: Vec<AgreementsExpectedInvoicesAgreementsResponsePeriodsItem>,
}

impl AgreementsExpectedInvoicesAgreementsResponse {
    pub fn builder() -> AgreementsExpectedInvoicesAgreementsResponseBuilder {
        <AgreementsExpectedInvoicesAgreementsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsExpectedInvoicesAgreementsResponseBuilder {
    agreement_id: Option<String>,
    number: Option<String>,
    currency: Option<String>,
    periods: Option<Vec<AgreementsExpectedInvoicesAgreementsResponsePeriodsItem>>,
}

impl AgreementsExpectedInvoicesAgreementsResponseBuilder {
    pub fn agreement_id(mut self, value: impl Into<String>) -> Self {
        self.agreement_id = Some(value.into());
        self
    }

    pub fn number(mut self, value: impl Into<String>) -> Self {
        self.number = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn periods(
        mut self,
        value: Vec<AgreementsExpectedInvoicesAgreementsResponsePeriodsItem>,
    ) -> Self {
        self.periods = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgreementsExpectedInvoicesAgreementsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`agreement_id`](AgreementsExpectedInvoicesAgreementsResponseBuilder::agreement_id)
    /// - [`number`](AgreementsExpectedInvoicesAgreementsResponseBuilder::number)
    /// - [`currency`](AgreementsExpectedInvoicesAgreementsResponseBuilder::currency)
    /// - [`periods`](AgreementsExpectedInvoicesAgreementsResponseBuilder::periods)
    pub fn build(self) -> Result<AgreementsExpectedInvoicesAgreementsResponse, BuildError> {
        Ok(AgreementsExpectedInvoicesAgreementsResponse {
            agreement_id: self
                .agreement_id
                .ok_or_else(|| BuildError::missing_field("agreement_id"))?,
            number: self
                .number
                .ok_or_else(|| BuildError::missing_field("number"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            periods: self
                .periods
                .ok_or_else(|| BuildError::missing_field("periods"))?,
        })
    }
}
