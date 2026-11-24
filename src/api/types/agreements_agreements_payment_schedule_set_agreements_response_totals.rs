pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgreementsPaymentScheduleSetAgreementsResponseTotals {
    #[serde(default)]
    pub principal: String,
    #[serde(default)]
    pub interest: String,
    #[serde(default)]
    pub total: String,
}

impl AgreementsPaymentScheduleSetAgreementsResponseTotals {
    pub fn builder() -> AgreementsPaymentScheduleSetAgreementsResponseTotalsBuilder {
        <AgreementsPaymentScheduleSetAgreementsResponseTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsPaymentScheduleSetAgreementsResponseTotalsBuilder {
    principal: Option<String>,
    interest: Option<String>,
    total: Option<String>,
}

impl AgreementsPaymentScheduleSetAgreementsResponseTotalsBuilder {
    pub fn principal(mut self, value: impl Into<String>) -> Self {
        self.principal = Some(value.into());
        self
    }

    pub fn interest(mut self, value: impl Into<String>) -> Self {
        self.interest = Some(value.into());
        self
    }

    pub fn total(mut self, value: impl Into<String>) -> Self {
        self.total = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AgreementsPaymentScheduleSetAgreementsResponseTotals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`principal`](AgreementsPaymentScheduleSetAgreementsResponseTotalsBuilder::principal)
    /// - [`interest`](AgreementsPaymentScheduleSetAgreementsResponseTotalsBuilder::interest)
    /// - [`total`](AgreementsPaymentScheduleSetAgreementsResponseTotalsBuilder::total)
    pub fn build(self) -> Result<AgreementsPaymentScheduleSetAgreementsResponseTotals, BuildError> {
        Ok(AgreementsPaymentScheduleSetAgreementsResponseTotals {
            principal: self
                .principal
                .ok_or_else(|| BuildError::missing_field("principal"))?,
            interest: self
                .interest
                .ok_or_else(|| BuildError::missing_field("interest"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
