pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub month: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex4: Option<EeTsdAnnexesSetDeclarationsRequestAnnex4>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex5: Option<EeTsdAnnexesSetDeclarationsRequestAnnex5>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annex6: Option<EeTsdAnnexesSetDeclarationsRequestAnnex6>,
}

impl EeTsdAnnexesSetDeclarationsRequest {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsRequestBuilder {
        <EeTsdAnnexesSetDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsRequestBuilder {
    year: Option<i64>,
    month: Option<i64>,
    annex4: Option<EeTsdAnnexesSetDeclarationsRequestAnnex4>,
    annex5: Option<EeTsdAnnexesSetDeclarationsRequestAnnex5>,
    annex6: Option<EeTsdAnnexesSetDeclarationsRequestAnnex6>,
}

impl EeTsdAnnexesSetDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn month(mut self, value: i64) -> Self {
        self.month = Some(value);
        self
    }

    pub fn annex4(mut self, value: EeTsdAnnexesSetDeclarationsRequestAnnex4) -> Self {
        self.annex4 = Some(value);
        self
    }

    pub fn annex5(mut self, value: EeTsdAnnexesSetDeclarationsRequestAnnex5) -> Self {
        self.annex5 = Some(value);
        self
    }

    pub fn annex6(mut self, value: EeTsdAnnexesSetDeclarationsRequestAnnex6) -> Self {
        self.annex6 = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](EeTsdAnnexesSetDeclarationsRequestBuilder::year)
    /// - [`month`](EeTsdAnnexesSetDeclarationsRequestBuilder::month)
    pub fn build(self) -> Result<EeTsdAnnexesSetDeclarationsRequest, BuildError> {
        Ok(EeTsdAnnexesSetDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            month: self
                .month
                .ok_or_else(|| BuildError::missing_field("month"))?,
            annex4: self.annex4,
            annex5: self.annex5,
            annex6: self.annex6,
        })
    }
}
