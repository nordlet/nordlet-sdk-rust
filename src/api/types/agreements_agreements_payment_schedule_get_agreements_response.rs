pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgreementsPaymentScheduleGetAgreementsResponse {
    #[serde(rename = "agreementId")]
    #[serde(default)]
    pub agreement_id: String,
    #[serde(default)]
    pub currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default)]
    pub rows: Vec<AgreementsPaymentScheduleGetAgreementsResponseRowsItem>,
    #[serde(default)]
    pub totals: AgreementsPaymentScheduleGetAgreementsResponseTotals,
}

impl AgreementsPaymentScheduleGetAgreementsResponse {
    pub fn builder() -> AgreementsPaymentScheduleGetAgreementsResponseBuilder {
        <AgreementsPaymentScheduleGetAgreementsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsPaymentScheduleGetAgreementsResponseBuilder {
    agreement_id: Option<String>,
    currency: Option<String>,
    value: Option<String>,
    rows: Option<Vec<AgreementsPaymentScheduleGetAgreementsResponseRowsItem>>,
    totals: Option<AgreementsPaymentScheduleGetAgreementsResponseTotals>,
}

impl AgreementsPaymentScheduleGetAgreementsResponseBuilder {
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
        value: Vec<AgreementsPaymentScheduleGetAgreementsResponseRowsItem>,
    ) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn totals(mut self, value: AgreementsPaymentScheduleGetAgreementsResponseTotals) -> Self {
        self.totals = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgreementsPaymentScheduleGetAgreementsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`agreement_id`](AgreementsPaymentScheduleGetAgreementsResponseBuilder::agreement_id)
    /// - [`currency`](AgreementsPaymentScheduleGetAgreementsResponseBuilder::currency)
    /// - [`rows`](AgreementsPaymentScheduleGetAgreementsResponseBuilder::rows)
    /// - [`totals`](AgreementsPaymentScheduleGetAgreementsResponseBuilder::totals)
    pub fn build(self) -> Result<AgreementsPaymentScheduleGetAgreementsResponse, BuildError> {
        Ok(AgreementsPaymentScheduleGetAgreementsResponse {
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
