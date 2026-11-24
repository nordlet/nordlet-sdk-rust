pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItInailAutoliquidazioneComputeDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub positions: Vec<ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItem>,
    #[serde(rename = "rataAnticipata")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rata_anticipata: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rateazione: Option<bool>,
    #[serde(rename = "codiceDitta")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codice_ditta: Option<String>,
    #[serde(rename = "codiceDittaControlCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codice_ditta_control_code: Option<String>,
    #[serde(rename = "sedeInail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sede_inail: Option<String>,
}

impl ItInailAutoliquidazioneComputeDeclarationsRequest {
    pub fn builder() -> ItInailAutoliquidazioneComputeDeclarationsRequestBuilder {
        <ItInailAutoliquidazioneComputeDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItInailAutoliquidazioneComputeDeclarationsRequestBuilder {
    year: Option<i64>,
    positions: Option<Vec<ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItem>>,
    rata_anticipata: Option<String>,
    rateazione: Option<bool>,
    codice_ditta: Option<String>,
    codice_ditta_control_code: Option<String>,
    sede_inail: Option<String>,
}

impl ItInailAutoliquidazioneComputeDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn positions(
        mut self,
        value: Vec<ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItem>,
    ) -> Self {
        self.positions = Some(value);
        self
    }

    pub fn rata_anticipata(mut self, value: impl Into<String>) -> Self {
        self.rata_anticipata = Some(value.into());
        self
    }

    pub fn rateazione(mut self, value: bool) -> Self {
        self.rateazione = Some(value);
        self
    }

    pub fn codice_ditta(mut self, value: impl Into<String>) -> Self {
        self.codice_ditta = Some(value.into());
        self
    }

    pub fn codice_ditta_control_code(mut self, value: impl Into<String>) -> Self {
        self.codice_ditta_control_code = Some(value.into());
        self
    }

    pub fn sede_inail(mut self, value: impl Into<String>) -> Self {
        self.sede_inail = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItInailAutoliquidazioneComputeDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](ItInailAutoliquidazioneComputeDeclarationsRequestBuilder::year)
    /// - [`positions`](ItInailAutoliquidazioneComputeDeclarationsRequestBuilder::positions)
    pub fn build(self) -> Result<ItInailAutoliquidazioneComputeDeclarationsRequest, BuildError> {
        Ok(ItInailAutoliquidazioneComputeDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            positions: self
                .positions
                .ok_or_else(|| BuildError::missing_field("positions"))?,
            rata_anticipata: self.rata_anticipata,
            rateazione: self.rateazione,
            codice_ditta: self.codice_ditta,
            codice_ditta_control_code: self.codice_ditta_control_code,
            sede_inail: self.sede_inail,
        })
    }
}
