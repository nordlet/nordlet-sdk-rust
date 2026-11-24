pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgreementsPaymentScheduleSetAgreementsResponseRowsItem {
    #[serde(rename = "dueDate")]
    #[serde(default)]
    pub due_date: NaiveDate,
    #[serde(default)]
    pub principal: String,
    #[serde(default)]
    pub interest: String,
    #[serde(default)]
    pub total: String,
    #[serde(rename = "principalOutstanding")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal_outstanding: Option<String>,
}

impl AgreementsPaymentScheduleSetAgreementsResponseRowsItem {
    pub fn builder() -> AgreementsPaymentScheduleSetAgreementsResponseRowsItemBuilder {
        <AgreementsPaymentScheduleSetAgreementsResponseRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsPaymentScheduleSetAgreementsResponseRowsItemBuilder {
    due_date: Option<NaiveDate>,
    principal: Option<String>,
    interest: Option<String>,
    total: Option<String>,
    principal_outstanding: Option<String>,
}

impl AgreementsPaymentScheduleSetAgreementsResponseRowsItemBuilder {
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

    pub fn total(mut self, value: impl Into<String>) -> Self {
        self.total = Some(value.into());
        self
    }

    pub fn principal_outstanding(mut self, value: impl Into<String>) -> Self {
        self.principal_outstanding = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AgreementsPaymentScheduleSetAgreementsResponseRowsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`due_date`](AgreementsPaymentScheduleSetAgreementsResponseRowsItemBuilder::due_date)
    /// - [`principal`](AgreementsPaymentScheduleSetAgreementsResponseRowsItemBuilder::principal)
    /// - [`interest`](AgreementsPaymentScheduleSetAgreementsResponseRowsItemBuilder::interest)
    /// - [`total`](AgreementsPaymentScheduleSetAgreementsResponseRowsItemBuilder::total)
    pub fn build(
        self,
    ) -> Result<AgreementsPaymentScheduleSetAgreementsResponseRowsItem, BuildError> {
        Ok(AgreementsPaymentScheduleSetAgreementsResponseRowsItem {
            due_date: self
                .due_date
                .ok_or_else(|| BuildError::missing_field("due_date"))?,
            principal: self
                .principal
                .ok_or_else(|| BuildError::missing_field("principal"))?,
            interest: self
                .interest
                .ok_or_else(|| BuildError::missing_field("interest"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            principal_outstanding: self.principal_outstanding,
        })
    }
}
