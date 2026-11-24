pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrRevaluationComputeDeclarationsResponseRowsItem {
    #[serde(rename = "employeeId")]
    #[serde(default)]
    pub employee_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub fund: String,
    #[serde(default)]
    pub revaluation: String,
    #[serde(rename = "substituteTax")]
    #[serde(default)]
    pub substitute_tax: String,
    #[serde(rename = "fundAfter")]
    #[serde(default)]
    pub fund_after: String,
}

impl ItTfrRevaluationComputeDeclarationsResponseRowsItem {
    pub fn builder() -> ItTfrRevaluationComputeDeclarationsResponseRowsItemBuilder {
        <ItTfrRevaluationComputeDeclarationsResponseRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrRevaluationComputeDeclarationsResponseRowsItemBuilder {
    employee_id: Option<String>,
    name: Option<String>,
    fund: Option<String>,
    revaluation: Option<String>,
    substitute_tax: Option<String>,
    fund_after: Option<String>,
}

impl ItTfrRevaluationComputeDeclarationsResponseRowsItemBuilder {
    pub fn employee_id(mut self, value: impl Into<String>) -> Self {
        self.employee_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn fund(mut self, value: impl Into<String>) -> Self {
        self.fund = Some(value.into());
        self
    }

    pub fn revaluation(mut self, value: impl Into<String>) -> Self {
        self.revaluation = Some(value.into());
        self
    }

    pub fn substitute_tax(mut self, value: impl Into<String>) -> Self {
        self.substitute_tax = Some(value.into());
        self
    }

    pub fn fund_after(mut self, value: impl Into<String>) -> Self {
        self.fund_after = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItTfrRevaluationComputeDeclarationsResponseRowsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`employee_id`](ItTfrRevaluationComputeDeclarationsResponseRowsItemBuilder::employee_id)
    /// - [`name`](ItTfrRevaluationComputeDeclarationsResponseRowsItemBuilder::name)
    /// - [`fund`](ItTfrRevaluationComputeDeclarationsResponseRowsItemBuilder::fund)
    /// - [`revaluation`](ItTfrRevaluationComputeDeclarationsResponseRowsItemBuilder::revaluation)
    /// - [`substitute_tax`](ItTfrRevaluationComputeDeclarationsResponseRowsItemBuilder::substitute_tax)
    /// - [`fund_after`](ItTfrRevaluationComputeDeclarationsResponseRowsItemBuilder::fund_after)
    pub fn build(self) -> Result<ItTfrRevaluationComputeDeclarationsResponseRowsItem, BuildError> {
        Ok(ItTfrRevaluationComputeDeclarationsResponseRowsItem {
            employee_id: self
                .employee_id
                .ok_or_else(|| BuildError::missing_field("employee_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            fund: self.fund.ok_or_else(|| BuildError::missing_field("fund"))?,
            revaluation: self
                .revaluation
                .ok_or_else(|| BuildError::missing_field("revaluation"))?,
            substitute_tax: self
                .substitute_tax
                .ok_or_else(|| BuildError::missing_field("substitute_tax"))?,
            fund_after: self
                .fund_after
                .ok_or_else(|| BuildError::missing_field("fund_after"))?,
        })
    }
}
