pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItem {
    /// 6200: registry code of the related person
    #[serde(rename = "registryCode")]
    #[serde(default)]
    pub registry_code: String,
    /// 6210
    #[serde(default)]
    pub name: String,
    /// 6220: ISO 3166-1 alpha-2 country
    #[serde(default)]
    pub country: String,
    /// 6230: taxable amount
    #[serde(default)]
    pub amount: String,
    /// 6240: 621 transfer price, 6211 transfer price with a party under TuMS § 52¹, 622 income not received or cost not incurred, 623 hybrid mismatch (TuMS §§ 54⁷, 54⁸), 624 market value on a transfer to a tonnage unit
    #[serde(rename = "typeCode")]
    pub type_code: EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemTypeCode,
}

impl EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItem {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemBuilder {
        <EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemBuilder {
    registry_code: Option<String>,
    name: Option<String>,
    country: Option<String>,
    amount: Option<String>,
    type_code: Option<EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemTypeCode>,
}

impl EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemBuilder {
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

    pub fn type_code(
        mut self,
        value: EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemTypeCode,
    ) -> Self {
        self.type_code = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`registry_code`](EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemBuilder::registry_code)
    /// - [`name`](EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemBuilder::name)
    /// - [`country`](EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemBuilder::country)
    /// - [`amount`](EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemBuilder::amount)
    /// - [`type_code`](EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemBuilder::type_code)
    pub fn build(
        self,
    ) -> Result<EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItem, BuildError> {
        Ok(
            EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItem {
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
