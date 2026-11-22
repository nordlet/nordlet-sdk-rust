pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Us1099NecListDeclarationsResponse {
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub year: f64,
    #[serde(default)]
    pub threshold: String,
    #[serde(default)]
    pub forms: Vec<Us1099NecListDeclarationsResponseFormsItem>,
    #[serde(default)]
    pub excluded: Vec<Us1099NecListDeclarationsResponseExcludedItem>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl Us1099NecListDeclarationsResponse {
    pub fn builder() -> Us1099NecListDeclarationsResponseBuilder {
        <Us1099NecListDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Us1099NecListDeclarationsResponseBuilder {
    year: Option<f64>,
    threshold: Option<String>,
    forms: Option<Vec<Us1099NecListDeclarationsResponseFormsItem>>,
    excluded: Option<Vec<Us1099NecListDeclarationsResponseExcludedItem>>,
    warnings: Option<Vec<String>>,
}

impl Us1099NecListDeclarationsResponseBuilder {
    pub fn year(mut self, value: f64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn threshold(mut self, value: impl Into<String>) -> Self {
        self.threshold = Some(value.into());
        self
    }

    pub fn forms(mut self, value: Vec<Us1099NecListDeclarationsResponseFormsItem>) -> Self {
        self.forms = Some(value);
        self
    }

    pub fn excluded(mut self, value: Vec<Us1099NecListDeclarationsResponseExcludedItem>) -> Self {
        self.excluded = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Us1099NecListDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](Us1099NecListDeclarationsResponseBuilder::year)
    /// - [`threshold`](Us1099NecListDeclarationsResponseBuilder::threshold)
    /// - [`forms`](Us1099NecListDeclarationsResponseBuilder::forms)
    /// - [`excluded`](Us1099NecListDeclarationsResponseBuilder::excluded)
    /// - [`warnings`](Us1099NecListDeclarationsResponseBuilder::warnings)
    pub fn build(self) -> Result<Us1099NecListDeclarationsResponse, BuildError> {
        Ok(Us1099NecListDeclarationsResponse {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            threshold: self
                .threshold
                .ok_or_else(|| BuildError::missing_field("threshold"))?,
            forms: self
                .forms
                .ok_or_else(|| BuildError::missing_field("forms"))?,
            excluded: self
                .excluded
                .ok_or_else(|| BuildError::missing_field("excluded"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
