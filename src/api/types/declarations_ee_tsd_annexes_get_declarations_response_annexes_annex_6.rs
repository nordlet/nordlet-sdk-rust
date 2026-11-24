pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6 {
    #[serde(default)]
    pub fields: Vec<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItem>,
    #[serde(default)]
    pub reductions: Vec<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItem>,
    #[serde(rename = "relatedParties")]
    #[serde(default)]
    pub related_parties: Vec<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem>,
}

impl EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6 {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6Builder {
        <EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6Builder {
    fields: Option<Vec<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItem>>,
    reductions: Option<Vec<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItem>>,
    related_parties:
        Option<Vec<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem>>,
}

impl EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6Builder {
    pub fn fields(
        mut self,
        value: Vec<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6FieldsItem>,
    ) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn reductions(
        mut self,
        value: Vec<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItem>,
    ) -> Self {
        self.reductions = Some(value);
        self
    }

    pub fn related_parties(
        mut self,
        value: Vec<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6RelatedPartiesItem>,
    ) -> Self {
        self.related_parties = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fields`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6Builder::fields)
    /// - [`reductions`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6Builder::reductions)
    /// - [`related_parties`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6Builder::related_parties)
    pub fn build(self) -> Result<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6, BuildError> {
        Ok(EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6 {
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
