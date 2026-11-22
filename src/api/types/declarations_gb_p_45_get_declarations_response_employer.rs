pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbP45GetDeclarationsResponseEmployer {
    #[serde(rename = "officeNumber")]
    #[serde(default)]
    pub office_number: String,
    #[serde(default)]
    pub reference: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub address: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postcode: Option<String>,
}

impl GbP45GetDeclarationsResponseEmployer {
    pub fn builder() -> GbP45GetDeclarationsResponseEmployerBuilder {
        <GbP45GetDeclarationsResponseEmployerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP45GetDeclarationsResponseEmployerBuilder {
    office_number: Option<String>,
    reference: Option<String>,
    name: Option<String>,
    address: Option<Vec<String>>,
    postcode: Option<String>,
}

impl GbP45GetDeclarationsResponseEmployerBuilder {
    pub fn office_number(mut self, value: impl Into<String>) -> Self {
        self.office_number = Some(value.into());
        self
    }

    pub fn reference(mut self, value: impl Into<String>) -> Self {
        self.reference = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn address(mut self, value: Vec<String>) -> Self {
        self.address = Some(value);
        self
    }

    pub fn postcode(mut self, value: impl Into<String>) -> Self {
        self.postcode = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GbP45GetDeclarationsResponseEmployer`].
    /// This method will fail if any of the following fields are not set:
    /// - [`office_number`](GbP45GetDeclarationsResponseEmployerBuilder::office_number)
    /// - [`reference`](GbP45GetDeclarationsResponseEmployerBuilder::reference)
    /// - [`name`](GbP45GetDeclarationsResponseEmployerBuilder::name)
    /// - [`address`](GbP45GetDeclarationsResponseEmployerBuilder::address)
    pub fn build(self) -> Result<GbP45GetDeclarationsResponseEmployer, BuildError> {
        Ok(GbP45GetDeclarationsResponseEmployer {
            office_number: self
                .office_number
                .ok_or_else(|| BuildError::missing_field("office_number"))?,
            reference: self
                .reference
                .ok_or_else(|| BuildError::missing_field("reference"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            postcode: self.postcode,
        })
    }
}
