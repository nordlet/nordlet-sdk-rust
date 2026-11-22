pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbReturnFactsGetDeclarationsResponse {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub facts: GbReturnFactsGetDeclarationsResponseFacts,
}

impl GbReturnFactsGetDeclarationsResponse {
    pub fn builder() -> GbReturnFactsGetDeclarationsResponseBuilder {
        <GbReturnFactsGetDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbReturnFactsGetDeclarationsResponseBuilder {
    year: Option<i64>,
    facts: Option<GbReturnFactsGetDeclarationsResponseFacts>,
}

impl GbReturnFactsGetDeclarationsResponseBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn facts(mut self, value: GbReturnFactsGetDeclarationsResponseFacts) -> Self {
        self.facts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GbReturnFactsGetDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](GbReturnFactsGetDeclarationsResponseBuilder::year)
    /// - [`facts`](GbReturnFactsGetDeclarationsResponseBuilder::facts)
    pub fn build(self) -> Result<GbReturnFactsGetDeclarationsResponse, BuildError> {
        Ok(GbReturnFactsGetDeclarationsResponse {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            facts: self
                .facts
                .ok_or_else(|| BuildError::missing_field("facts"))?,
        })
    }
}
