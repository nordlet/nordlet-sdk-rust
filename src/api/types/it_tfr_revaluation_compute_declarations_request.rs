pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrRevaluationComputeDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(rename = "foiPreviousDecember")]
    #[serde(default)]
    pub foi_previous_december: String,
    #[serde(rename = "foiDecember")]
    #[serde(default)]
    pub foi_december: String,
    #[serde(default)]
    pub funds: Vec<ItTfrRevaluationComputeDeclarationsRequestFundsItem>,
}

impl ItTfrRevaluationComputeDeclarationsRequest {
    pub fn builder() -> ItTfrRevaluationComputeDeclarationsRequestBuilder {
        <ItTfrRevaluationComputeDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrRevaluationComputeDeclarationsRequestBuilder {
    year: Option<i64>,
    foi_previous_december: Option<String>,
    foi_december: Option<String>,
    funds: Option<Vec<ItTfrRevaluationComputeDeclarationsRequestFundsItem>>,
}

impl ItTfrRevaluationComputeDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn foi_previous_december(mut self, value: impl Into<String>) -> Self {
        self.foi_previous_december = Some(value.into());
        self
    }

    pub fn foi_december(mut self, value: impl Into<String>) -> Self {
        self.foi_december = Some(value.into());
        self
    }

    pub fn funds(
        mut self,
        value: Vec<ItTfrRevaluationComputeDeclarationsRequestFundsItem>,
    ) -> Self {
        self.funds = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItTfrRevaluationComputeDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](ItTfrRevaluationComputeDeclarationsRequestBuilder::year)
    /// - [`foi_previous_december`](ItTfrRevaluationComputeDeclarationsRequestBuilder::foi_previous_december)
    /// - [`foi_december`](ItTfrRevaluationComputeDeclarationsRequestBuilder::foi_december)
    /// - [`funds`](ItTfrRevaluationComputeDeclarationsRequestBuilder::funds)
    pub fn build(self) -> Result<ItTfrRevaluationComputeDeclarationsRequest, BuildError> {
        Ok(ItTfrRevaluationComputeDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            foi_previous_december: self
                .foi_previous_december
                .ok_or_else(|| BuildError::missing_field("foi_previous_december"))?,
            foi_december: self
                .foi_december
                .ok_or_else(|| BuildError::missing_field("foi_december"))?,
            funds: self
                .funds
                .ok_or_else(|| BuildError::missing_field("funds"))?,
        })
    }
}
