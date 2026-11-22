pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesReverseSalesResponseDeliveryAddress {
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

impl InvoicesReverseSalesResponseDeliveryAddress {
    pub fn builder() -> InvoicesReverseSalesResponseDeliveryAddressBuilder {
        <InvoicesReverseSalesResponseDeliveryAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesReverseSalesResponseDeliveryAddressBuilder {
    street: Option<String>,
    city: Option<String>,
    postal_code: Option<String>,
    country_code: Option<String>,
    subdivision: Option<String>,
}

impl InvoicesReverseSalesResponseDeliveryAddressBuilder {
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

    /// Consumes the builder and constructs a [`InvoicesReverseSalesResponseDeliveryAddress`].
    pub fn build(self) -> Result<InvoicesReverseSalesResponseDeliveryAddress, BuildError> {
        Ok(InvoicesReverseSalesResponseDeliveryAddress {
            street: self.street,
            city: self.city,
            postal_code: self.postal_code,
            country_code: self.country_code,
            subdivision: self.subdivision,
        })
    }
}
