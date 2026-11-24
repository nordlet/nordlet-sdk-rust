pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponseInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex4: Option<EeTsdAnnexesSetDeclarationsResponseInputAnnex4>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex5: Option<EeTsdAnnexesSetDeclarationsResponseInputAnnex5>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex6: Option<EeTsdAnnexesSetDeclarationsResponseInputAnnex6>,
}

impl EeTsdAnnexesSetDeclarationsResponseInput {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseInputBuilder {
        <EeTsdAnnexesSetDeclarationsResponseInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseInputBuilder {
    annex4: Option<EeTsdAnnexesSetDeclarationsResponseInputAnnex4>,
    annex5: Option<EeTsdAnnexesSetDeclarationsResponseInputAnnex5>,
    annex6: Option<EeTsdAnnexesSetDeclarationsResponseInputAnnex6>,
}

impl EeTsdAnnexesSetDeclarationsResponseInputBuilder {
    pub fn annex4(mut self, value: EeTsdAnnexesSetDeclarationsResponseInputAnnex4) -> Self {
        self.annex4 = Some(value);
        self
    }

    pub fn annex5(mut self, value: EeTsdAnnexesSetDeclarationsResponseInputAnnex5) -> Self {
        self.annex5 = Some(value);
        self
    }

    pub fn annex6(mut self, value: EeTsdAnnexesSetDeclarationsResponseInputAnnex6) -> Self {
        self.annex6 = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponseInput`].
    pub fn build(self) -> Result<EeTsdAnnexesSetDeclarationsResponseInput, BuildError> {
        Ok(EeTsdAnnexesSetDeclarationsResponseInput {
            annex4: self.annex4,
            annex5: self.annex5,
            annex6: self.annex6,
        })
    }
}
