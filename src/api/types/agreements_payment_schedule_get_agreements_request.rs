pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgreementsPaymentScheduleGetAgreementsRequest {
    #[serde(default)]
    pub id: String,
}

impl AgreementsPaymentScheduleGetAgreementsRequest {
    pub fn builder() -> AgreementsPaymentScheduleGetAgreementsRequestBuilder {
        <AgreementsPaymentScheduleGetAgreementsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsPaymentScheduleGetAgreementsRequestBuilder {
    id: Option<String>,
}

impl AgreementsPaymentScheduleGetAgreementsRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AgreementsPaymentScheduleGetAgreementsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AgreementsPaymentScheduleGetAgreementsRequestBuilder::id)
    pub fn build(self) -> Result<AgreementsPaymentScheduleGetAgreementsRequest, BuildError> {
        Ok(AgreementsPaymentScheduleGetAgreementsRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
