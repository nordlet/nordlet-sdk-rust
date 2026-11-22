pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SalesTaxExemptionsCancelPartnersRequest {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "cancelledOn")]
    #[serde(default)]
    pub cancelled_on: NaiveDate,
}

impl SalesTaxExemptionsCancelPartnersRequest {
    pub fn builder() -> SalesTaxExemptionsCancelPartnersRequestBuilder {
        <SalesTaxExemptionsCancelPartnersRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SalesTaxExemptionsCancelPartnersRequestBuilder {
    id: Option<String>,
    cancelled_on: Option<NaiveDate>,
}

impl SalesTaxExemptionsCancelPartnersRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn cancelled_on(mut self, value: NaiveDate) -> Self {
        self.cancelled_on = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SalesTaxExemptionsCancelPartnersRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SalesTaxExemptionsCancelPartnersRequestBuilder::id)
    /// - [`cancelled_on`](SalesTaxExemptionsCancelPartnersRequestBuilder::cancelled_on)
    pub fn build(self) -> Result<SalesTaxExemptionsCancelPartnersRequest, BuildError> {
        Ok(SalesTaxExemptionsCancelPartnersRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            cancelled_on: self
                .cancelled_on
                .ok_or_else(|| BuildError::missing_field("cancelled_on"))?,
        })
    }
}
