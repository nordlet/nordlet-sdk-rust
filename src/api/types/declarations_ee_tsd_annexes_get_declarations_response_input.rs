pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsResponseInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex4: Option<EeTsdAnnexesGetDeclarationsResponseInputAnnex4>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex5: Option<EeTsdAnnexesGetDeclarationsResponseInputAnnex5>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex6: Option<EeTsdAnnexesGetDeclarationsResponseInputAnnex6>,
}

impl EeTsdAnnexesGetDeclarationsResponseInput {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsResponseInputBuilder {
        <EeTsdAnnexesGetDeclarationsResponseInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsResponseInputBuilder {
    annex4: Option<EeTsdAnnexesGetDeclarationsResponseInputAnnex4>,
    annex5: Option<EeTsdAnnexesGetDeclarationsResponseInputAnnex5>,
    annex6: Option<EeTsdAnnexesGetDeclarationsResponseInputAnnex6>,
}

impl EeTsdAnnexesGetDeclarationsResponseInputBuilder {
    pub fn annex4(mut self, value: EeTsdAnnexesGetDeclarationsResponseInputAnnex4) -> Self {
        self.annex4 = Some(value);
        self
    }

    pub fn annex5(mut self, value: EeTsdAnnexesGetDeclarationsResponseInputAnnex5) -> Self {
        self.annex5 = Some(value);
        self
    }

    pub fn annex6(mut self, value: EeTsdAnnexesGetDeclarationsResponseInputAnnex6) -> Self {
        self.annex6 = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsResponseInput`].
    pub fn build(self) -> Result<EeTsdAnnexesGetDeclarationsResponseInput, BuildError> {
        Ok(EeTsdAnnexesGetDeclarationsResponseInput {
            annex4: self.annex4,
            annex5: self.annex5,
            annex6: self.annex6,
        })
    }
}
