pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsResponse {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub month: i64,
    #[serde(default)]
    pub input: EeTsdAnnexesGetDeclarationsResponseInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annexes: Option<EeTsdAnnexesGetDeclarationsResponseAnnexes>,
}

impl EeTsdAnnexesGetDeclarationsResponse {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsResponseBuilder {
        <EeTsdAnnexesGetDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsResponseBuilder {
    year: Option<i64>,
    month: Option<i64>,
    input: Option<EeTsdAnnexesGetDeclarationsResponseInput>,
    annexes: Option<EeTsdAnnexesGetDeclarationsResponseAnnexes>,
}

impl EeTsdAnnexesGetDeclarationsResponseBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn month(mut self, value: i64) -> Self {
        self.month = Some(value);
        self
    }

    pub fn input(mut self, value: EeTsdAnnexesGetDeclarationsResponseInput) -> Self {
        self.input = Some(value);
        self
    }

    pub fn annexes(mut self, value: EeTsdAnnexesGetDeclarationsResponseAnnexes) -> Self {
        self.annexes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](EeTsdAnnexesGetDeclarationsResponseBuilder::year)
    /// - [`month`](EeTsdAnnexesGetDeclarationsResponseBuilder::month)
    /// - [`input`](EeTsdAnnexesGetDeclarationsResponseBuilder::input)
    pub fn build(self) -> Result<EeTsdAnnexesGetDeclarationsResponse, BuildError> {
        Ok(EeTsdAnnexesGetDeclarationsResponse {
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
