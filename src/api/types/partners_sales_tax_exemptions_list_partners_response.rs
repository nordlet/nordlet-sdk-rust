pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SalesTaxExemptionsListPartnersResponse {
    #[serde(default)]
    pub items: Vec<SalesTaxExemptionsListPartnersResponseItemsItem>,
}

impl SalesTaxExemptionsListPartnersResponse {
    pub fn builder() -> SalesTaxExemptionsListPartnersResponseBuilder {
        <SalesTaxExemptionsListPartnersResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SalesTaxExemptionsListPartnersResponseBuilder {
    items: Option<Vec<SalesTaxExemptionsListPartnersResponseItemsItem>>,
}

impl SalesTaxExemptionsListPartnersResponseBuilder {
    pub fn items(mut self, value: Vec<SalesTaxExemptionsListPartnersResponseItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SalesTaxExemptionsListPartnersResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`items`](SalesTaxExemptionsListPartnersResponseBuilder::items)
    pub fn build(self) -> Result<SalesTaxExemptionsListPartnersResponse, BuildError> {
        Ok(SalesTaxExemptionsListPartnersResponse {
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
