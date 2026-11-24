pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MtFs7GenerateDeclarationsResponse {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub boxes: Vec<MtFs7GenerateDeclarationsResponseBoxesItem>,
    #[serde(rename = "leftToPayer")]
    #[serde(default)]
    pub left_to_payer: Vec<String>,
    #[serde(rename = "fileName")]
    #[serde(default)]
    pub file_name: String,
    /// The working copy, base64
    #[serde(default)]
    pub pdf: String,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub source: String,
}

impl MtFs7GenerateDeclarationsResponse {
    pub fn builder() -> MtFs7GenerateDeclarationsResponseBuilder {
        <MtFs7GenerateDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MtFs7GenerateDeclarationsResponseBuilder {
    year: Option<i64>,
    boxes: Option<Vec<MtFs7GenerateDeclarationsResponseBoxesItem>>,
    left_to_payer: Option<Vec<String>>,
    file_name: Option<String>,
    pdf: Option<String>,
    warnings: Option<Vec<String>>,
    source: Option<String>,
}

impl MtFs7GenerateDeclarationsResponseBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn boxes(mut self, value: Vec<MtFs7GenerateDeclarationsResponseBoxesItem>) -> Self {
        self.boxes = Some(value);
        self
    }

    pub fn left_to_payer(mut self, value: Vec<String>) -> Self {
        self.left_to_payer = Some(value);
        self
    }

    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    pub fn pdf(mut self, value: impl Into<String>) -> Self {
        self.pdf = Some(value.into());
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MtFs7GenerateDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](MtFs7GenerateDeclarationsResponseBuilder::year)
    /// - [`boxes`](MtFs7GenerateDeclarationsResponseBuilder::boxes)
    /// - [`left_to_payer`](MtFs7GenerateDeclarationsResponseBuilder::left_to_payer)
    /// - [`file_name`](MtFs7GenerateDeclarationsResponseBuilder::file_name)
    /// - [`pdf`](MtFs7GenerateDeclarationsResponseBuilder::pdf)
    /// - [`warnings`](MtFs7GenerateDeclarationsResponseBuilder::warnings)
    /// - [`source`](MtFs7GenerateDeclarationsResponseBuilder::source)
    pub fn build(self) -> Result<MtFs7GenerateDeclarationsResponse, BuildError> {
        Ok(MtFs7GenerateDeclarationsResponse {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            boxes: self
                .boxes
                .ok_or_else(|| BuildError::missing_field("boxes"))?,
            left_to_payer: self
                .left_to_payer
                .ok_or_else(|| BuildError::missing_field("left_to_payer"))?,
            file_name: self
                .file_name
                .ok_or_else(|| BuildError::missing_field("file_name"))?,
            pdf: self.pdf.ok_or_else(|| BuildError::missing_field("pdf"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
