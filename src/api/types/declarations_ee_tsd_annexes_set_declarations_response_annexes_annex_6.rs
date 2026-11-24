pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6 {
    #[serde(default)]
    pub fields: Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItem>,
    #[serde(default)]
    pub reductions: Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6ReductionsItem>,
    #[serde(rename = "relatedParties")]
    #[serde(default)]
    pub related_parties: Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem>,
}

impl EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6 {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6Builder {
        <EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6Builder {
    fields: Option<Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItem>>,
    reductions: Option<Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6ReductionsItem>>,
    related_parties:
        Option<Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem>>,
}

impl EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6Builder {
    pub fn fields(
        mut self,
        value: Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6FieldsItem>,
    ) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn reductions(
        mut self,
        value: Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6ReductionsItem>,
    ) -> Self {
        self.reductions = Some(value);
        self
    }

    pub fn related_parties(
        mut self,
        value: Vec<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem>,
    ) -> Self {
        self.related_parties = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fields`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6Builder::fields)
    /// - [`reductions`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6Builder::reductions)
    /// - [`related_parties`](EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6Builder::related_parties)
    pub fn build(self) -> Result<EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6, BuildError> {
        Ok(EeTsdAnnexesSetDeclarationsResponseAnnexesAnnex6 {
            fields: self
                .fields
                .ok_or_else(|| BuildError::missing_field("fields"))?,
            reductions: self
                .reductions
                .ok_or_else(|| BuildError::missing_field("reductions"))?,
            related_parties: self
                .related_parties
                .ok_or_else(|| BuildError::missing_field("related_parties"))?,
        })
    }
}
