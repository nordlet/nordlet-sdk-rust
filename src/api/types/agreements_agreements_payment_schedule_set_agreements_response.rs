pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgreementsPaymentScheduleSetAgreementsResponse {
    #[serde(rename = "agreementId")]
    #[serde(default)]
    pub agreement_id: String,
    #[serde(default)]
    pub currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default)]
    pub rows: Vec<AgreementsPaymentScheduleSetAgreementsResponseRowsItem>,
    #[serde(default)]
    pub totals: AgreementsPaymentScheduleSetAgreementsResponseTotals,
}

impl AgreementsPaymentScheduleSetAgreementsResponse {
    pub fn builder() -> AgreementsPaymentScheduleSetAgreementsResponseBuilder {
        <AgreementsPaymentScheduleSetAgreementsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsPaymentScheduleSetAgreementsResponseBuilder {
    agreement_id: Option<String>,
    currency: Option<String>,
    value: Option<String>,
    rows: Option<Vec<AgreementsPaymentScheduleSetAgreementsResponseRowsItem>>,
    totals: Option<AgreementsPaymentScheduleSetAgreementsResponseTotals>,
}

impl AgreementsPaymentScheduleSetAgreementsResponseBuilder {
    pub fn agreement_id(mut self, value: impl Into<String>) -> Self {
        self.agreement_id = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn rows(
        mut self,
        value: Vec<AgreementsPaymentScheduleSetAgreementsResponseRowsItem>,
    ) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn totals(mut self, value: AgreementsPaymentScheduleSetAgreementsResponseTotals) -> Self {
        self.totals = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgreementsPaymentScheduleSetAgreementsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`agreement_id`](AgreementsPaymentScheduleSetAgreementsResponseBuilder::agreement_id)
    /// - [`currency`](AgreementsPaymentScheduleSetAgreementsResponseBuilder::currency)
    /// - [`rows`](AgreementsPaymentScheduleSetAgreementsResponseBuilder::rows)
    /// - [`totals`](AgreementsPaymentScheduleSetAgreementsResponseBuilder::totals)
    pub fn build(self) -> Result<AgreementsPaymentScheduleSetAgreementsResponse, BuildError> {
        Ok(AgreementsPaymentScheduleSetAgreementsResponse {
            agreement_id: self
                .agreement_id
                .ok_or_else(|| BuildError::missing_field("agreement_id"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            value: self.value,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
            totals: self
                .totals
                .ok_or_else(|| BuildError::missing_field("totals"))?,
        })
    }
}
