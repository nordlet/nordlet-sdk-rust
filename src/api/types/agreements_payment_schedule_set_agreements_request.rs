pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgreementsPaymentScheduleSetAgreementsRequest {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub rows: Vec<AgreementsPaymentScheduleSetAgreementsRequestRowsItem>,
}

impl AgreementsPaymentScheduleSetAgreementsRequest {
    pub fn builder() -> AgreementsPaymentScheduleSetAgreementsRequestBuilder {
        <AgreementsPaymentScheduleSetAgreementsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsPaymentScheduleSetAgreementsRequestBuilder {
    id: Option<String>,
    rows: Option<Vec<AgreementsPaymentScheduleSetAgreementsRequestRowsItem>>,
}

impl AgreementsPaymentScheduleSetAgreementsRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn rows(
        mut self,
        value: Vec<AgreementsPaymentScheduleSetAgreementsRequestRowsItem>,
    ) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgreementsPaymentScheduleSetAgreementsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AgreementsPaymentScheduleSetAgreementsRequestBuilder::id)
    /// - [`rows`](AgreementsPaymentScheduleSetAgreementsRequestBuilder::rows)
    pub fn build(self) -> Result<AgreementsPaymentScheduleSetAgreementsRequest, BuildError> {
        Ok(AgreementsPaymentScheduleSetAgreementsRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
