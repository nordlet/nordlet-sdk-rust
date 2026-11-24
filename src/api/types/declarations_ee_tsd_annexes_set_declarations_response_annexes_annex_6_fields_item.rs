pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItem {
    /// The element of tsd_schema, named by its code
    #[serde(default)]
    pub element: String,
    #[serde(default)]
    pub amount: String,
}

impl EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItem {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder {
        <EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder {
    element: Option<String>,
    amount: Option<String>,
}

impl EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder {
    pub fn element(mut self, value: impl Into<String>) -> Self {
        self.element = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`element`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder::element)
    /// - [`amount`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItem, BuildError> {
        Ok(EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItem {
            element: self
                .element
                .ok_or_else(|| BuildError::missing_field("element"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
