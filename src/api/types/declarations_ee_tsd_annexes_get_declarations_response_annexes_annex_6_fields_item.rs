pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItem {
    /// The element of tsd_schema, named by its code
    #[serde(default)]
    pub element: String,
    #[serde(default)]
    pub amount: String,
}

impl EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItem {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder {
        <EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder {
    element: Option<String>,
    amount: Option<String>,
}

impl EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder {
    pub fn element(mut self, value: impl Into<String>) -> Self {
        self.element = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`element`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder::element)
    /// - [`amount`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItem, BuildError> {
        Ok(EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItem {
            element: self
                .element
                .ok_or_else(|| BuildError::missing_field("element"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
