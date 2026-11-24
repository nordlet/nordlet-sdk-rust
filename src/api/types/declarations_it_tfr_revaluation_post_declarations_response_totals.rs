pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrRevaluationPostDeclarationsResponseTotals {
    #[serde(default)]
    pub revaluation: String,
    #[serde(rename = "substituteTax")]
    #[serde(default)]
    pub substitute_tax: String,
    #[serde(rename = "accontoNextYear")]
    #[serde(default)]
    pub acconto_next_year: String,
}

impl ItTfrRevaluationPostDeclarationsResponseTotals {
    pub fn builder() -> ItTfrRevaluationPostDeclarationsResponseTotalsBuilder {
        <ItTfrRevaluationPostDeclarationsResponseTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrRevaluationPostDeclarationsResponseTotalsBuilder {
    revaluation: Option<String>,
    substitute_tax: Option<String>,
    acconto_next_year: Option<String>,
}

impl ItTfrRevaluationPostDeclarationsResponseTotalsBuilder {
    pub fn revaluation(mut self, value: impl Into<String>) -> Self {
        self.revaluation = Some(value.into());
        self
    }

    pub fn substitute_tax(mut self, value: impl Into<String>) -> Self {
        self.substitute_tax = Some(value.into());
        self
    }

    pub fn acconto_next_year(mut self, value: impl Into<String>) -> Self {
        self.acconto_next_year = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItTfrRevaluationPostDeclarationsResponseTotals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`revaluation`](ItTfrRevaluationPostDeclarationsResponseTotalsBuilder::revaluation)
    /// - [`substitute_tax`](ItTfrRevaluationPostDeclarationsResponseTotalsBuilder::substitute_tax)
    /// - [`acconto_next_year`](ItTfrRevaluationPostDeclarationsResponseTotalsBuilder::acconto_next_year)
    pub fn build(self) -> Result<ItTfrRevaluationPostDeclarationsResponseTotals, BuildError> {
        Ok(ItTfrRevaluationPostDeclarationsResponseTotals {
            revaluation: self
                .revaluation
                .ok_or_else(|| BuildError::missing_field("revaluation"))?,
            substitute_tax: self
                .substitute_tax
                .ok_or_else(|| BuildError::missing_field("substitute_tax"))?,
            acconto_next_year: self
                .acconto_next_year
                .ok_or_else(|| BuildError::missing_field("acconto_next_year"))?,
        })
    }
}
