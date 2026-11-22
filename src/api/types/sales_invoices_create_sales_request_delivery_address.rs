pub use crate::prelude::*;

/// Where the goods or services are delivered, when not at the customer's address; it decides the state of the sales tax when `salesTaxJurisdiction` is not given.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesCreateSalesRequestDeliveryAddress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(rename = "countryCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// ISO 3166-2 code of the state, province or UK nation, such as US-CA or GB-SCT
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subdivision: Option<String>,
}

impl InvoicesCreateSalesRequestDeliveryAddress {
    pub fn builder() -> InvoicesCreateSalesRequestDeliveryAddressBuilder {
        <InvoicesCreateSalesRequestDeliveryAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesCreateSalesRequestDeliveryAddressBuilder {
    street: Option<String>,
    city: Option<String>,
    postal_code: Option<String>,
    country_code: Option<String>,
    subdivision: Option<String>,
}

impl InvoicesCreateSalesRequestDeliveryAddressBuilder {
    pub fn street(mut self, value: impl Into<String>) -> Self {
        self.street = Some(value.into());
        self
    }

    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    pub fn country_code(mut self, value: impl Into<String>) -> Self {
        self.country_code = Some(value.into());
        self
    }

    pub fn subdivision(mut self, value: impl Into<String>) -> Self {
        self.subdivision = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoicesCreateSalesRequestDeliveryAddress`].
    pub fn build(self) -> Result<InvoicesCreateSalesRequestDeliveryAddress, BuildError> {
        Ok(InvoicesCreateSalesRequestDeliveryAddress {
            street: self.street,
            city: self.city,
            postal_code: self.postal_code,
            country_code: self.country_code,
            subdivision: self.subdivision,
        })
    }
}
