pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrRevaluationPostDeclarationsRequestFundsItem {
    #[serde(rename = "employeeId")]
    #[serde(default)]
    pub employee_id: String,
    #[serde(default)]
    pub amount: String,
}

impl ItTfrRevaluationPostDeclarationsRequestFundsItem {
    pub fn builder() -> ItTfrRevaluationPostDeclarationsRequestFundsItemBuilder {
        <ItTfrRevaluationPostDeclarationsRequestFundsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrRevaluationPostDeclarationsRequestFundsItemBuilder {
    employee_id: Option<String>,
    amount: Option<String>,
}

impl ItTfrRevaluationPostDeclarationsRequestFundsItemBuilder {
    pub fn employee_id(mut self, value: impl Into<String>) -> Self {
        self.employee_id = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItTfrRevaluationPostDeclarationsRequestFundsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`employee_id`](ItTfrRevaluationPostDeclarationsRequestFundsItemBuilder::employee_id)
    /// - [`amount`](ItTfrRevaluationPostDeclarationsRequestFundsItemBuilder::amount)
    pub fn build(self) -> Result<ItTfrRevaluationPostDeclarationsRequestFundsItem, BuildError> {
        Ok(ItTfrRevaluationPostDeclarationsRequestFundsItem {
            employee_id: self
                .employee_id
                .ok_or_else(|| BuildError::missing_field("employee_id"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
