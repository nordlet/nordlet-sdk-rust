pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LvEmployeeNoticeGenerateDeclarationsResponse {
    #[serde(rename = "fileName")]
    #[serde(default)]
    pub file_name: String,
    #[serde(rename = "entryDate")]
    #[serde(default)]
    pub entry_date: NaiveDate,
    #[serde(default)]
    pub xml: String,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl LvEmployeeNoticeGenerateDeclarationsResponse {
    pub fn builder() -> LvEmployeeNoticeGenerateDeclarationsResponseBuilder {
        <LvEmployeeNoticeGenerateDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LvEmployeeNoticeGenerateDeclarationsResponseBuilder {
    file_name: Option<String>,
    entry_date: Option<NaiveDate>,
    xml: Option<String>,
    warnings: Option<Vec<String>>,
}

impl LvEmployeeNoticeGenerateDeclarationsResponseBuilder {
    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    pub fn entry_date(mut self, value: NaiveDate) -> Self {
        self.entry_date = Some(value);
        self
    }

    pub fn xml(mut self, value: impl Into<String>) -> Self {
        self.xml = Some(value.into());
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LvEmployeeNoticeGenerateDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`file_name`](LvEmployeeNoticeGenerateDeclarationsResponseBuilder::file_name)
    /// - [`entry_date`](LvEmployeeNoticeGenerateDeclarationsResponseBuilder::entry_date)
    /// - [`xml`](LvEmployeeNoticeGenerateDeclarationsResponseBuilder::xml)
    /// - [`warnings`](LvEmployeeNoticeGenerateDeclarationsResponseBuilder::warnings)
    pub fn build(self) -> Result<LvEmployeeNoticeGenerateDeclarationsResponse, BuildError> {
        Ok(LvEmployeeNoticeGenerateDeclarationsResponse {
            file_name: self
                .file_name
                .ok_or_else(|| BuildError::missing_field("file_name"))?,
            entry_date: self
                .entry_date
                .ok_or_else(|| BuildError::missing_field("entry_date"))?,
            xml: self.xml.ok_or_else(|| BuildError::missing_field("xml"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
