pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItem {
    #[serde(default)]
    pub pat: String,
    #[serde(rename = "patControlCode")]
    #[serde(default)]
    pub pat_control_code: String,
    #[serde(default)]
    pub voce: String,
    #[serde(rename = "tassoRegolazione")]
    #[serde(default)]
    pub tasso_regolazione: String,
    #[serde(rename = "tassoRata")]
    #[serde(default)]
    pub tasso_rata: String,
    #[serde(rename = "riduzioneRegolazione")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub riduzione_regolazione: Option<String>,
    #[serde(rename = "riduzioneRata")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub riduzione_rata: Option<String>,
    #[serde(rename = "quoteEsenti")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_esenti: Option<String>,
    #[serde(rename = "retribuzioniRata")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retribuzioni_rata: Option<String>,
    #[serde(rename = "employeeIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_ids: Option<Vec<String>>,
}

impl ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItem {
    pub fn builder() -> ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItemBuilder {
        <ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItemBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItemBuilder {
    pat: Option<String>,
    pat_control_code: Option<String>,
    voce: Option<String>,
    tasso_regolazione: Option<String>,
    tasso_rata: Option<String>,
    riduzione_regolazione: Option<String>,
    riduzione_rata: Option<String>,
    quote_esenti: Option<String>,
    retribuzioni_rata: Option<String>,
    employee_ids: Option<Vec<String>>,
}

impl ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItemBuilder {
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

    pub fn tasso_regolazione(mut self, value: impl Into<String>) -> Self {
        self.tasso_regolazione = Some(value.into());
        self
    }

    pub fn tasso_rata(mut self, value: impl Into<String>) -> Self {
        self.tasso_rata = Some(value.into());
        self
    }

    pub fn riduzione_regolazione(mut self, value: impl Into<String>) -> Self {
        self.riduzione_regolazione = Some(value.into());
        self
    }

    pub fn riduzione_rata(mut self, value: impl Into<String>) -> Self {
        self.riduzione_rata = Some(value.into());
        self
    }

    pub fn quote_esenti(mut self, value: impl Into<String>) -> Self {
        self.quote_esenti = Some(value.into());
        self
    }

    pub fn retribuzioni_rata(mut self, value: impl Into<String>) -> Self {
        self.retribuzioni_rata = Some(value.into());
        self
    }

    pub fn employee_ids(mut self, value: Vec<String>) -> Self {
        self.employee_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pat`](ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItemBuilder::pat)
    /// - [`pat_control_code`](ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItemBuilder::pat_control_code)
    /// - [`voce`](ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItemBuilder::voce)
    /// - [`tasso_regolazione`](ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItemBuilder::tasso_regolazione)
    /// - [`tasso_rata`](ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItemBuilder::tasso_rata)
    pub fn build(
        self,
    ) -> Result<ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItem, BuildError> {
        Ok(
            ItInailAutoliquidazioneComputeDeclarationsRequestPositionsItem {
                pat: self.pat.ok_or_else(|| BuildError::missing_field("pat"))?,
                pat_control_code: self
                    .pat_control_code
                    .ok_or_else(|| BuildError::missing_field("pat_control_code"))?,
                voce: self.voce.ok_or_else(|| BuildError::missing_field("voce"))?,
                tasso_regolazione: self
                    .tasso_regolazione
                    .ok_or_else(|| BuildError::missing_field("tasso_regolazione"))?,
                tasso_rata: self
                    .tasso_rata
                    .ok_or_else(|| BuildError::missing_field("tasso_rata"))?,
                riduzione_regolazione: self.riduzione_regolazione,
                riduzione_rata: self.riduzione_rata,
                quote_esenti: self.quote_esenti,
                retribuzioni_rata: self.retribuzioni_rata,
                employee_ids: self.employee_ids,
            },
        )
    }
}
