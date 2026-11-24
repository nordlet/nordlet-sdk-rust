pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponseF24Item {
    #[serde(rename = "codiceSede")]
    #[serde(default)]
    pub codice_sede: String,
    #[serde(rename = "codiceDitta")]
    #[serde(default)]
    pub codice_ditta: String,
    #[serde(default)]
    pub cc: String,
    #[serde(rename = "numeroRiferimento")]
    #[serde(default)]
    pub numero_riferimento: String,
    #[serde(default)]
    pub causale: String,
    #[serde(default)]
    pub importo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credito: Option<bool>,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponseF24Item {
    pub fn builder() -> ItInailAutoliquidazioneComputeDeclarationsResponseF24ItemBuilder {
        <ItInailAutoliquidazioneComputeDeclarationsResponseF24ItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponseF24ItemBuilder {
    codice_sede: Option<String>,
    codice_ditta: Option<String>,
    cc: Option<String>,
    numero_riferimento: Option<String>,
    causale: Option<String>,
    importo: Option<String>,
    credito: Option<bool>,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponseF24ItemBuilder {
    pub fn codice_sede(mut self, value: impl Into<String>) -> Self {
        self.codice_sede = Some(value.into());
        self
    }

    pub fn codice_ditta(mut self, value: impl Into<String>) -> Self {
        self.codice_ditta = Some(value.into());
        self
    }

    pub fn cc(mut self, value: impl Into<String>) -> Self {
        self.cc = Some(value.into());
        self
    }

    pub fn numero_riferimento(mut self, value: impl Into<String>) -> Self {
        self.numero_riferimento = Some(value.into());
        self
    }

    pub fn causale(mut self, value: impl Into<String>) -> Self {
        self.causale = Some(value.into());
        self
    }

    pub fn importo(mut self, value: impl Into<String>) -> Self {
        self.importo = Some(value.into());
        self
    }

    pub fn credito(mut self, value: bool) -> Self {
        self.credito = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItInailAutoliquidazioneComputeDeclarationsResponseF24Item`].
    /// This method will fail if any of the following fields are not set:
    /// - [`codice_sede`](ItInailAutoliquidazioneComputeDeclarationsResponseF24ItemBuilder::codice_sede)
    /// - [`codice_ditta`](ItInailAutoliquidazioneComputeDeclarationsResponseF24ItemBuilder::codice_ditta)
    /// - [`cc`](ItInailAutoliquidazioneComputeDeclarationsResponseF24ItemBuilder::cc)
    /// - [`numero_riferimento`](ItInailAutoliquidazioneComputeDeclarationsResponseF24ItemBuilder::numero_riferimento)
    /// - [`causale`](ItInailAutoliquidazioneComputeDeclarationsResponseF24ItemBuilder::causale)
    /// - [`importo`](ItInailAutoliquidazioneComputeDeclarationsResponseF24ItemBuilder::importo)
    pub fn build(
        self,
    ) -> Result<ItInailAutoliquidazioneComputeDeclarationsResponseF24Item, BuildError> {
        Ok(ItInailAutoliquidazioneComputeDeclarationsResponseF24Item {
            codice_sede: self
                .codice_sede
                .ok_or_else(|| BuildError::missing_field("codice_sede"))?,
            codice_ditta: self
                .codice_ditta
                .ok_or_else(|| BuildError::missing_field("codice_ditta"))?,
            cc: self.cc.ok_or_else(|| BuildError::missing_field("cc"))?,
            numero_riferimento: self
                .numero_riferimento
                .ok_or_else(|| BuildError::missing_field("numero_riferimento"))?,
            causale: self
                .causale
                .ok_or_else(|| BuildError::missing_field("causale"))?,
            importo: self
                .importo
                .ok_or_else(|| BuildError::missing_field("importo"))?,
            credito: self.credito,
        })
    }
}
