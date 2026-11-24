pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponseRegolazione {
    #[serde(default)]
    pub totale: String,
    #[serde(default)]
    pub addizionale: String,
    #[serde(rename = "rataAnticipata")]
    #[serde(default)]
    pub rata_anticipata: String,
    #[serde(default)]
    pub importo: String,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponseRegolazione {
    pub fn builder() -> ItInailAutoliquidazioneComputeDeclarationsResponseRegolazioneBuilder {
        <ItInailAutoliquidazioneComputeDeclarationsResponseRegolazioneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponseRegolazioneBuilder {
    totale: Option<String>,
    addizionale: Option<String>,
    rata_anticipata: Option<String>,
    importo: Option<String>,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponseRegolazioneBuilder {
    pub fn totale(mut self, value: impl Into<String>) -> Self {
        self.totale = Some(value.into());
        self
    }

    pub fn addizionale(mut self, value: impl Into<String>) -> Self {
        self.addizionale = Some(value.into());
        self
    }

    pub fn rata_anticipata(mut self, value: impl Into<String>) -> Self {
        self.rata_anticipata = Some(value.into());
        self
    }

    pub fn importo(mut self, value: impl Into<String>) -> Self {
        self.importo = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItInailAutoliquidazioneComputeDeclarationsResponseRegolazione`].
    /// This method will fail if any of the following fields are not set:
    /// - [`totale`](ItInailAutoliquidazioneComputeDeclarationsResponseRegolazioneBuilder::totale)
    /// - [`addizionale`](ItInailAutoliquidazioneComputeDeclarationsResponseRegolazioneBuilder::addizionale)
    /// - [`rata_anticipata`](ItInailAutoliquidazioneComputeDeclarationsResponseRegolazioneBuilder::rata_anticipata)
    /// - [`importo`](ItInailAutoliquidazioneComputeDeclarationsResponseRegolazioneBuilder::importo)
    pub fn build(
        self,
    ) -> Result<ItInailAutoliquidazioneComputeDeclarationsResponseRegolazione, BuildError> {
        Ok(
            ItInailAutoliquidazioneComputeDeclarationsResponseRegolazione {
                totale: self
                    .totale
                    .ok_or_else(|| BuildError::missing_field("totale"))?,
                addizionale: self
                    .addizionale
                    .ok_or_else(|| BuildError::missing_field("addizionale"))?,
                rata_anticipata: self
                    .rata_anticipata
                    .ok_or_else(|| BuildError::missing_field("rata_anticipata"))?,
                importo: self
                    .importo
                    .ok_or_else(|| BuildError::missing_field("importo"))?,
            },
        )
    }
}
