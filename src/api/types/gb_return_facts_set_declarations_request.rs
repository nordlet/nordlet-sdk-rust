pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbReturnFactsSetDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub facts: GbReturnFactsSetDeclarationsRequestFacts,
}

impl GbReturnFactsSetDeclarationsRequest {
    pub fn builder() -> GbReturnFactsSetDeclarationsRequestBuilder {
        <GbReturnFactsSetDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbReturnFactsSetDeclarationsRequestBuilder {
    year: Option<i64>,
    facts: Option<GbReturnFactsSetDeclarationsRequestFacts>,
}

impl GbReturnFactsSetDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn facts(mut self, value: GbReturnFactsSetDeclarationsRequestFacts) -> Self {
        self.facts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GbReturnFactsSetDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](GbReturnFactsSetDeclarationsRequestBuilder::year)
    /// - [`facts`](GbReturnFactsSetDeclarationsRequestBuilder::facts)
    pub fn build(self) -> Result<GbReturnFactsSetDeclarationsRequest, BuildError> {
        Ok(GbReturnFactsSetDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            facts: self
                .facts
                .ok_or_else(|| BuildError::missing_field("facts"))?,
        })
    }
}
