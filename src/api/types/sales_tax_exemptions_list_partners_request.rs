pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SalesTaxExemptionsListPartnersRequest {
    #[serde(rename = "partnerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partner_id: Option<String>,
}

impl SalesTaxExemptionsListPartnersRequest {
    pub fn builder() -> SalesTaxExemptionsListPartnersRequestBuilder {
        <SalesTaxExemptionsListPartnersRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SalesTaxExemptionsListPartnersRequestBuilder {
    partner_id: Option<String>,
}

impl SalesTaxExemptionsListPartnersRequestBuilder {
    pub fn partner_id(mut self, value: impl Into<String>) -> Self {
        self.partner_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SalesTaxExemptionsListPartnersRequest`].
    pub fn build(self) -> Result<SalesTaxExemptionsListPartnersRequest, BuildError> {
        Ok(SalesTaxExemptionsListPartnersRequest {
            partner_id: self.partner_id,
        })
    }
}
