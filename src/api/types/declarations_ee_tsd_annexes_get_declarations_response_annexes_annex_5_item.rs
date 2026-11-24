pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5Item {
    /// The element of tsd_schema, named by its code
    #[serde(default)]
    pub element: String,
    #[serde(default)]
    pub amount: String,
}

impl EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5Item {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5ItemBuilder {
        <EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5ItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5ItemBuilder {
    element: Option<String>,
    amount: Option<String>,
}

impl EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5ItemBuilder {
    pub fn element(mut self, value: impl Into<String>) -> Self {
        self.element = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5Item`].
    /// This method will fail if any of the following fields are not set:
    /// - [`element`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5ItemBuilder::element)
    /// - [`amount`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5ItemBuilder::amount)
    pub fn build(self) -> Result<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5Item, BuildError> {
        Ok(EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex5Item {
            element: self
                .element
                .ok_or_else(|| BuildError::missing_field("element"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
