pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgreementsExpectedInvoicesAgreementsRequest {
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<NaiveDate>,
}

impl AgreementsExpectedInvoicesAgreementsRequest {
    pub fn builder() -> AgreementsExpectedInvoicesAgreementsRequestBuilder {
        <AgreementsExpectedInvoicesAgreementsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsExpectedInvoicesAgreementsRequestBuilder {
    id: Option<String>,
    to: Option<NaiveDate>,
}

impl AgreementsExpectedInvoicesAgreementsRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn to(mut self, value: NaiveDate) -> Self {
        self.to = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgreementsExpectedInvoicesAgreementsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AgreementsExpectedInvoicesAgreementsRequestBuilder::id)
    pub fn build(self) -> Result<AgreementsExpectedInvoicesAgreementsRequest, BuildError> {
        Ok(AgreementsExpectedInvoicesAgreementsRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            to: self.to,
        })
    }
}
