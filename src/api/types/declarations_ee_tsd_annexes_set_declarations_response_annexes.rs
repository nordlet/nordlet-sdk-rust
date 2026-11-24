pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponseAnnexes {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex4: Option<Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex4Item>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex5: Option<Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5Item>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex6: Option<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6>,
    /// Added to code 114; negative when annex 5 or 6 gives back more than the annexes add
    #[serde(rename = "incomeTax")]
    #[serde(default)]
    pub income_tax: String,
    /// Code 4180, added to code 115
    #[serde(rename = "socialTax")]
    #[serde(default)]
    pub social_tax: String,
}

impl EeTsdAnnexesSetDeclarationsResponseAnnexes {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseAnnexesBuilder {
        <EeTsdAnnexesSetDeclarationsResponseAnnexesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseAnnexesBuilder {
    annex4: Option<Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex4Item>>,
    annex5: Option<Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5Item>>,
    annex6: Option<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6>,
    income_tax: Option<String>,
    social_tax: Option<String>,
}

impl EeTsdAnnexesSetDeclarationsResponseAnnexesBuilder {
    pub fn annex4(
        mut self,
        value: Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex4Item>,
    ) -> Self {
        self.annex4 = Some(value);
        self
    }

    pub fn annex5(
        mut self,
        value: Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5Item>,
    ) -> Self {
        self.annex5 = Some(value);
        self
    }

    pub fn annex6(mut self, value: EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6) -> Self {
        self.annex6 = Some(value);
        self
    }

    pub fn income_tax(mut self, value: impl Into<String>) -> Self {
        self.income_tax = Some(value.into());
        self
    }

    pub fn social_tax(mut self, value: impl Into<String>) -> Self {
        self.social_tax = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponseAnnexes`].
    /// This method will fail if any of the following fields are not set:
    /// - [`income_tax`](EeTsdAnnexesSetDeclarationsResponseAnnexesBuilder::income_tax)
    /// - [`social_tax`](EeTsdAnnexesSetDeclarationsResponseAnnexesBuilder::social_tax)
    pub fn build(self) -> Result<EeTsdAnnexesSetDeclarationsResponseAnnexes, BuildError> {
        Ok(EeTsdAnnexesSetDeclarationsResponseAnnexes {
            annex4: self.annex4,
            annex5: self.annex5,
            annex6: self.annex6,
            income_tax: self
                .income_tax
                .ok_or_else(|| BuildError::missing_field("income_tax"))?,
            social_tax: self
                .social_tax
                .ok_or_else(|| BuildError::missing_field("social_tax"))?,
        })
    }
}
