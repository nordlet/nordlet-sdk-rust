pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4Item {
    /// The element of tsd_schema, named by its code
    #[serde(default)]
    pub element: String,
    #[serde(default)]
    pub amount: String,
}

impl EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4Item {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4ItemBuilder {
        <EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4ItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4ItemBuilder {
    element: Option<String>,
    amount: Option<String>,
}

impl EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4ItemBuilder {
    pub fn element(mut self, value: impl Into<String>) -> Self {
        self.element = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4Item`].
    /// This method will fail if any of the following fields are not set:
    /// - [`element`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4ItemBuilder::element)
    /// - [`amount`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4ItemBuilder::amount)
    pub fn build(self) -> Result<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4Item, BuildError> {
        Ok(EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex4Item {
            element: self
                .element
                .ok_or_else(|| BuildError::missing_field("element"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
