pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrRevaluationComputeDeclarationsRequestFundsItem {
    #[serde(rename = "employeeId")]
    #[serde(default)]
    pub employee_id: String,
    #[serde(default)]
    pub amount: String,
}

impl ItTfrRevaluationComputeDeclarationsRequestFundsItem {
    pub fn builder() -> ItTfrRevaluationComputeDeclarationsRequestFundsItemBuilder {
        <ItTfrRevaluationComputeDeclarationsRequestFundsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrRevaluationComputeDeclarationsRequestFundsItemBuilder {
    employee_id: Option<String>,
    amount: Option<String>,
}

impl ItTfrRevaluationComputeDeclarationsRequestFundsItemBuilder {
    pub fn employee_id(mut self, value: impl Into<String>) -> Self {
        self.employee_id = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItTfrRevaluationComputeDeclarationsRequestFundsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`employee_id`](ItTfrRevaluationComputeDeclarationsRequestFundsItemBuilder::employee_id)
    /// - [`amount`](ItTfrRevaluationComputeDeclarationsRequestFundsItemBuilder::amount)
    pub fn build(self) -> Result<ItTfrRevaluationComputeDeclarationsRequestFundsItem, BuildError> {
        Ok(ItTfrRevaluationComputeDeclarationsRequestFundsItem {
            employee_id: self
                .employee_id
                .ok_or_else(|| BuildError::missing_field("employee_id"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
