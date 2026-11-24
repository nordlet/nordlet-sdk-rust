pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponseRata {
    #[serde(default)]
    pub totale: String,
    #[serde(default)]
    pub addizionale: String,
    #[serde(default)]
    pub importo: String,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponseRata {
    pub fn builder() -> ItInailAutoliquidazioneComputeDeclarationsResponseRataBuilder {
        <ItInailAutoliquidazioneComputeDeclarationsResponseRataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponseRataBuilder {
    totale: Option<String>,
    addizionale: Option<String>,
    importo: Option<String>,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponseRataBuilder {
    pub fn totale(mut self, value: impl Into<String>) -> Self {
        self.totale = Some(value.into());
        self
    }

    pub fn addizionale(mut self, value: impl Into<String>) -> Self {
        self.addizionale = Some(value.into());
        self
    }

    pub fn importo(mut self, value: impl Into<String>) -> Self {
        self.importo = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItInailAutoliquidazioneComputeDeclarationsResponseRata`].
    /// This method will fail if any of the following fields are not set:
    /// - [`totale`](ItInailAutoliquidazioneComputeDeclarationsResponseRataBuilder::totale)
    /// - [`addizionale`](ItInailAutoliquidazioneComputeDeclarationsResponseRataBuilder::addizionale)
    /// - [`importo`](ItInailAutoliquidazioneComputeDeclarationsResponseRataBuilder::importo)
    pub fn build(
        self,
    ) -> Result<ItInailAutoliquidazioneComputeDeclarationsResponseRata, BuildError> {
        Ok(ItInailAutoliquidazioneComputeDeclarationsResponseRata {
            totale: self
                .totale
                .ok_or_else(|| BuildError::missing_field("totale"))?,
            addizionale: self
                .addizionale
                .ok_or_else(|| BuildError::missing_field("addizionale"))?,
            importo: self
                .importo
                .ok_or_else(|| BuildError::missing_field("importo"))?,
        })
    }
}
