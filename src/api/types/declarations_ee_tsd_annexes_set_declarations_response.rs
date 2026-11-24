pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponse {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub month: i64,
    #[serde(default)]
    pub input: EeTsdAnnexesSetDeclarationsResponseInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annexes: Option<EeTsdAnnexesSetDeclarationsResponseAnnexes>,
}

impl EeTsdAnnexesSetDeclarationsResponse {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseBuilder {
        <EeTsdAnnexesSetDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseBuilder {
    year: Option<i64>,
    month: Option<i64>,
    input: Option<EeTsdAnnexesSetDeclarationsResponseInput>,
    annexes: Option<EeTsdAnnexesSetDeclarationsResponseAnnexes>,
}

impl EeTsdAnnexesSetDeclarationsResponseBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn month(mut self, value: i64) -> Self {
        self.month = Some(value);
        self
    }

    pub fn input(mut self, value: EeTsdAnnexesSetDeclarationsResponseInput) -> Self {
        self.input = Some(value);
        self
    }

    pub fn annexes(mut self, value: EeTsdAnnexesSetDeclarationsResponseAnnexes) -> Self {
        self.annexes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](EeTsdAnnexesSetDeclarationsResponseBuilder::year)
    /// - [`month`](EeTsdAnnexesSetDeclarationsResponseBuilder::month)
    /// - [`input`](EeTsdAnnexesSetDeclarationsResponseBuilder::input)
    pub fn build(self) -> Result<EeTsdAnnexesSetDeclarationsResponse, BuildError> {
        Ok(EeTsdAnnexesSetDeclarationsResponse {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            month: self
                .month
                .ok_or_else(|| BuildError::missing_field("month"))?,
            input: self
                .input
                .ok_or_else(|| BuildError::missing_field("input"))?,
            annexes: self.annexes,
        })
    }
}
