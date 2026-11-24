pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrRevaluationComputeDeclarationsResponseTotals {
    #[serde(default)]
    pub revaluation: String,
    #[serde(rename = "substituteTax")]
    #[serde(default)]
    pub substitute_tax: String,
    #[serde(rename = "accontoNextYear")]
    #[serde(default)]
    pub acconto_next_year: String,
}

impl ItTfrRevaluationComputeDeclarationsResponseTotals {
    pub fn builder() -> ItTfrRevaluationComputeDeclarationsResponseTotalsBuilder {
        <ItTfrRevaluationComputeDeclarationsResponseTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrRevaluationComputeDeclarationsResponseTotalsBuilder {
    revaluation: Option<String>,
    substitute_tax: Option<String>,
    acconto_next_year: Option<String>,
}

impl ItTfrRevaluationComputeDeclarationsResponseTotalsBuilder {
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

    /// Consumes the builder and constructs a [`ItTfrRevaluationComputeDeclarationsResponseTotals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`revaluation`](ItTfrRevaluationComputeDeclarationsResponseTotalsBuilder::revaluation)
    /// - [`substitute_tax`](ItTfrRevaluationComputeDeclarationsResponseTotalsBuilder::substitute_tax)
    /// - [`acconto_next_year`](ItTfrRevaluationComputeDeclarationsResponseTotalsBuilder::acconto_next_year)
    pub fn build(self) -> Result<ItTfrRevaluationComputeDeclarationsResponseTotals, BuildError> {
        Ok(ItTfrRevaluationComputeDeclarationsResponseTotals {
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
