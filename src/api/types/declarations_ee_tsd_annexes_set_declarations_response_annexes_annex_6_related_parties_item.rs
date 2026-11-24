pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem {
    #[serde(rename = "registryCode")]
    #[serde(default)]
    pub registry_code: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub amount: String,
    #[serde(rename = "typeCode")]
    #[serde(default)]
    pub type_code: String,
}

impl EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItemBuilder {
        <EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItemBuilder {
    registry_code: Option<String>,
    name: Option<String>,
    country: Option<String>,
    amount: Option<String>,
    type_code: Option<String>,
}

impl EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItemBuilder {
    pub fn registry_code(mut self, value: impl Into<String>) -> Self {
        self.registry_code = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn type_code(mut self, value: impl Into<String>) -> Self {
        self.type_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`registry_code`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItemBuilder::registry_code)
    /// - [`name`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItemBuilder::name)
    /// - [`country`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItemBuilder::country)
    /// - [`amount`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItemBuilder::amount)
    /// - [`type_code`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItemBuilder::type_code)
    pub fn build(
        self,
    ) -> Result<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem, BuildError>
    {
        Ok(
            EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem {
                registry_code: self
                    .registry_code
                    .ok_or_else(|| BuildError::missing_field("registry_code"))?,
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
                country: self
                    .country
                    .ok_or_else(|| BuildError::missing_field("country"))?,
                amount: self
                    .amount
                    .ok_or_else(|| BuildError::missing_field("amount"))?,
                type_code: self
                    .type_code
                    .ok_or_else(|| BuildError::missing_field("type_code"))?,
            },
        )
    }
}
