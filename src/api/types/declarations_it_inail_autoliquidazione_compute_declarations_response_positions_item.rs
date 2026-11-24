pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItem {
    #[serde(default)]
    pub pat: String,
    #[serde(rename = "patControlCode")]
    #[serde(default)]
    pub pat_control_code: String,
    #[serde(default)]
    pub voce: String,
    #[serde(default)]
    pub employees: i64,
    #[serde(default)]
    pub retribuzioni: String,
    #[serde(rename = "quoteEsenti")]
    #[serde(default)]
    pub quote_esenti: String,
    #[serde(rename = "imponibileRegolazione")]
    #[serde(default)]
    pub imponibile_regolazione: String,
    #[serde(rename = "premioRegolazione")]
    #[serde(default)]
    pub premio_regolazione: String,
    #[serde(rename = "riduzioneRegolazione")]
    #[serde(default)]
    pub riduzione_regolazione: String,
    #[serde(rename = "totaleRegolazione")]
    #[serde(default)]
    pub totale_regolazione: String,
    #[serde(rename = "imponibileRata")]
    #[serde(default)]
    pub imponibile_rata: String,
    #[serde(rename = "premioRata")]
    #[serde(default)]
    pub premio_rata: String,
    #[serde(rename = "riduzioneRata")]
    #[serde(default)]
    pub riduzione_rata: String,
    #[serde(rename = "totaleRata")]
    #[serde(default)]
    pub totale_rata: String,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItem {
    pub fn builder() -> ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder {
        <ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder {
    pat: Option<String>,
    pat_control_code: Option<String>,
    voce: Option<String>,
    employees: Option<i64>,
    retribuzioni: Option<String>,
    quote_esenti: Option<String>,
    imponibile_regolazione: Option<String>,
    premio_regolazione: Option<String>,
    riduzione_regolazione: Option<String>,
    totale_regolazione: Option<String>,
    imponibile_rata: Option<String>,
    premio_rata: Option<String>,
    riduzione_rata: Option<String>,
    totale_rata: Option<String>,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder {
    pub fn pat(mut self, value: impl Into<String>) -> Self {
        self.pat = Some(value.into());
        self
    }

    pub fn pat_control_code(mut self, value: impl Into<String>) -> Self {
        self.pat_control_code = Some(value.into());
        self
    }

    pub fn voce(mut self, value: impl Into<String>) -> Self {
        self.voce = Some(value.into());
        self
    }

    pub fn employees(mut self, value: i64) -> Self {
        self.employees = Some(value);
        self
    }

    pub fn retribuzioni(mut self, value: impl Into<String>) -> Self {
        self.retribuzioni = Some(value.into());
        self
    }

    pub fn quote_esenti(mut self, value: impl Into<String>) -> Self {
        self.quote_esenti = Some(value.into());
        self
    }

    pub fn imponibile_regolazione(mut self, value: impl Into<String>) -> Self {
        self.imponibile_regolazione = Some(value.into());
        self
    }

    pub fn premio_regolazione(mut self, value: impl Into<String>) -> Self {
        self.premio_regolazione = Some(value.into());
        self
    }

    pub fn riduzione_regolazione(mut self, value: impl Into<String>) -> Self {
        self.riduzione_regolazione = Some(value.into());
        self
    }

    pub fn totale_regolazione(mut self, value: impl Into<String>) -> Self {
        self.totale_regolazione = Some(value.into());
        self
    }

    pub fn imponibile_rata(mut self, value: impl Into<String>) -> Self {
        self.imponibile_rata = Some(value.into());
        self
    }

    pub fn premio_rata(mut self, value: impl Into<String>) -> Self {
        self.premio_rata = Some(value.into());
        self
    }

    pub fn riduzione_rata(mut self, value: impl Into<String>) -> Self {
        self.riduzione_rata = Some(value.into());
        self
    }

    pub fn totale_rata(mut self, value: impl Into<String>) -> Self {
        self.totale_rata = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pat`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::pat)
    /// - [`pat_control_code`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::pat_control_code)
    /// - [`voce`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::voce)
    /// - [`employees`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::employees)
    /// - [`retribuzioni`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::retribuzioni)
    /// - [`quote_esenti`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::quote_esenti)
    /// - [`imponibile_regolazione`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::imponibile_regolazione)
    /// - [`premio_regolazione`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::premio_regolazione)
    /// - [`riduzione_regolazione`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::riduzione_regolazione)
    /// - [`totale_regolazione`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::totale_regolazione)
    /// - [`imponibile_rata`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::imponibile_rata)
    /// - [`premio_rata`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::premio_rata)
    /// - [`riduzione_rata`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::riduzione_rata)
    /// - [`totale_rata`](ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItemBuilder::totale_rata)
    pub fn build(
        self,
    ) -> Result<ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItem, BuildError> {
        Ok(
            ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItem {
                pat: self.pat.ok_or_else(|| BuildError::missing_field("pat"))?,
                pat_control_code: self
                    .pat_control_code
                    .ok_or_else(|| BuildError::missing_field("pat_control_code"))?,
                voce: self.voce.ok_or_else(|| BuildError::missing_field("voce"))?,
                employees: self
                    .employees
                    .ok_or_else(|| BuildError::missing_field("employees"))?,
                retribuzioni: self
                    .retribuzioni
                    .ok_or_else(|| BuildError::missing_field("retribuzioni"))?,
                quote_esenti: self
                    .quote_esenti
                    .ok_or_else(|| BuildError::missing_field("quote_esenti"))?,
                imponibile_regolazione: self
                    .imponibile_regolazione
                    .ok_or_else(|| BuildError::missing_field("imponibile_regolazione"))?,
                premio_regolazione: self
                    .premio_regolazione
                    .ok_or_else(|| BuildError::missing_field("premio_regolazione"))?,
                riduzione_regolazione: self
                    .riduzione_regolazione
                    .ok_or_else(|| BuildError::missing_field("riduzione_regolazione"))?,
                totale_regolazione: self
                    .totale_regolazione
                    .ok_or_else(|| BuildError::missing_field("totale_regolazione"))?,
                imponibile_rata: self
                    .imponibile_rata
                    .ok_or_else(|| BuildError::missing_field("imponibile_rata"))?,
                premio_rata: self
                    .premio_rata
                    .ok_or_else(|| BuildError::missing_field("premio_rata"))?,
                riduzione_rata: self
                    .riduzione_rata
                    .ok_or_else(|| BuildError::missing_field("riduzione_rata"))?,
                totale_rata: self
                    .totale_rata
                    .ok_or_else(|| BuildError::missing_field("totale_rata"))?,
            },
        )
    }
}
