pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponse {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub positions: Vec<ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItem>,
    #[serde(default)]
    pub regolazione: ItInailAutoliquidazioneComputeDeclarationsResponseRegolazione,
    #[serde(default)]
    pub rata: ItInailAutoliquidazioneComputeDeclarationsResponseRata,
    #[serde(default)]
    pub total: String,
    #[serde(default)]
    pub instalments: Vec<ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItem>,
    #[serde(default)]
    pub f24: Vec<ItInailAutoliquidazioneComputeDeclarationsResponseF24Item>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponse {
    pub fn builder() -> ItInailAutoliquidazioneComputeDeclarationsResponseBuilder {
        <ItInailAutoliquidazioneComputeDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponseBuilder {
    year: Option<i64>,
    positions: Option<Vec<ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItem>>,
    regolazione: Option<ItInailAutoliquidazioneComputeDeclarationsResponseRegolazione>,
    rata: Option<ItInailAutoliquidazioneComputeDeclarationsResponseRata>,
    total: Option<String>,
    instalments: Option<Vec<ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItem>>,
    f24: Option<Vec<ItInailAutoliquidazioneComputeDeclarationsResponseF24Item>>,
    warnings: Option<Vec<String>>,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponseBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn positions(
        mut self,
        value: Vec<ItInailAutoliquidazioneComputeDeclarationsResponsePositionsItem>,
    ) -> Self {
        self.positions = Some(value);
        self
    }

    pub fn regolazione(
        mut self,
        value: ItInailAutoliquidazioneComputeDeclarationsResponseRegolazione,
    ) -> Self {
        self.regolazione = Some(value);
        self
    }

    pub fn rata(mut self, value: ItInailAutoliquidazioneComputeDeclarationsResponseRata) -> Self {
        self.rata = Some(value);
        self
    }

    pub fn total(mut self, value: impl Into<String>) -> Self {
        self.total = Some(value.into());
        self
    }

    pub fn instalments(
        mut self,
        value: Vec<ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItem>,
    ) -> Self {
        self.instalments = Some(value);
        self
    }

    pub fn f24(
        mut self,
        value: Vec<ItInailAutoliquidazioneComputeDeclarationsResponseF24Item>,
    ) -> Self {
        self.f24 = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItInailAutoliquidazioneComputeDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](ItInailAutoliquidazioneComputeDeclarationsResponseBuilder::year)
    /// - [`positions`](ItInailAutoliquidazioneComputeDeclarationsResponseBuilder::positions)
    /// - [`regolazione`](ItInailAutoliquidazioneComputeDeclarationsResponseBuilder::regolazione)
    /// - [`rata`](ItInailAutoliquidazioneComputeDeclarationsResponseBuilder::rata)
    /// - [`total`](ItInailAutoliquidazioneComputeDeclarationsResponseBuilder::total)
    /// - [`instalments`](ItInailAutoliquidazioneComputeDeclarationsResponseBuilder::instalments)
    /// - [`f24`](ItInailAutoliquidazioneComputeDeclarationsResponseBuilder::f24)
    /// - [`warnings`](ItInailAutoliquidazioneComputeDeclarationsResponseBuilder::warnings)
    pub fn build(self) -> Result<ItInailAutoliquidazioneComputeDeclarationsResponse, BuildError> {
        Ok(ItInailAutoliquidazioneComputeDeclarationsResponse {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            positions: self
                .positions
                .ok_or_else(|| BuildError::missing_field("positions"))?,
            regolazione: self
                .regolazione
                .ok_or_else(|| BuildError::missing_field("regolazione"))?,
            rata: self.rata.ok_or_else(|| BuildError::missing_field("rata"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            instalments: self
                .instalments
                .ok_or_else(|| BuildError::missing_field("instalments"))?,
            f24: self.f24.ok_or_else(|| BuildError::missing_field("f24"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
