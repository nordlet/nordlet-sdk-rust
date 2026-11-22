pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbReturnFactsSetDeclarationsResponse {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub facts: GbReturnFactsSetDeclarationsResponseFacts,
}

impl GbReturnFactsSetDeclarationsResponse {
    pub fn builder() -> GbReturnFactsSetDeclarationsResponseBuilder {
        <GbReturnFactsSetDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbReturnFactsSetDeclarationsResponseBuilder {
    year: Option<i64>,
    facts: Option<GbReturnFactsSetDeclarationsResponseFacts>,
}

impl GbReturnFactsSetDeclarationsResponseBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn facts(mut self, value: GbReturnFactsSetDeclarationsResponseFacts) -> Self {
        self.facts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GbReturnFactsSetDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](GbReturnFactsSetDeclarationsResponseBuilder::year)
    /// - [`facts`](GbReturnFactsSetDeclarationsResponseBuilder::facts)
    pub fn build(self) -> Result<GbReturnFactsSetDeclarationsResponse, BuildError> {
        Ok(GbReturnFactsSetDeclarationsResponse {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            facts: self
                .facts
                .ok_or_else(|| BuildError::missing_field("facts"))?,
        })
    }
}
