pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5Item {
    /// The element of tsd_schema, named by its code
    #[serde(default)]
    pub element: String,
    #[serde(default)]
    pub amount: String,
}

impl EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5Item {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5ItemBuilder {
        <EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5ItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5ItemBuilder {
    element: Option<String>,
    amount: Option<String>,
}

impl EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5ItemBuilder {
    pub fn element(mut self, value: impl Into<String>) -> Self {
        self.element = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5Item`].
    /// This method will fail if any of the following fields are not set:
    /// - [`element`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5ItemBuilder::element)
    /// - [`amount`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5ItemBuilder::amount)
    pub fn build(self) -> Result<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5Item, BuildError> {
        Ok(EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex5Item {
            element: self
                .element
                .ok_or_else(|| BuildError::missing_field("element"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
