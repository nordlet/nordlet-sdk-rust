pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgreementsPaymentScheduleSetAgreementsRequestRowsItem {
    #[serde(rename = "dueDate")]
    #[serde(default)]
    pub due_date: NaiveDate,
    #[serde(default)]
    pub principal: String,
    #[serde(default)]
    pub interest: String,
}

impl AgreementsPaymentScheduleSetAgreementsRequestRowsItem {
    pub fn builder() -> AgreementsPaymentScheduleSetAgreementsRequestRowsItemBuilder {
        <AgreementsPaymentScheduleSetAgreementsRequestRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsPaymentScheduleSetAgreementsRequestRowsItemBuilder {
    due_date: Option<NaiveDate>,
    principal: Option<String>,
    interest: Option<String>,
}

impl AgreementsPaymentScheduleSetAgreementsRequestRowsItemBuilder {
    pub fn due_date(mut self, value: NaiveDate) -> Self {
        self.due_date = Some(value);
        self
    }

    pub fn principal(mut self, value: impl Into<String>) -> Self {
        self.principal = Some(value.into());
        self
    }

    pub fn interest(mut self, value: impl Into<String>) -> Self {
        self.interest = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AgreementsPaymentScheduleSetAgreementsRequestRowsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`due_date`](AgreementsPaymentScheduleSetAgreementsRequestRowsItemBuilder::due_date)
    /// - [`principal`](AgreementsPaymentScheduleSetAgreementsRequestRowsItemBuilder::principal)
    /// - [`interest`](AgreementsPaymentScheduleSetAgreementsRequestRowsItemBuilder::interest)
    pub fn build(
        self,
    ) -> Result<AgreementsPaymentScheduleSetAgreementsRequestRowsItem, BuildError> {
        Ok(AgreementsPaymentScheduleSetAgreementsRequestRowsItem {
            due_date: self
                .due_date
                .ok_or_else(|| BuildError::missing_field("due_date"))?,
            principal: self
                .principal
                .ok_or_else(|| BuildError::missing_field("principal"))?,
            interest: self
                .interest
                .ok_or_else(|| BuildError::missing_field("interest"))?,
        })
    }
}
