pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItem {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub amount: String,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItem {
    pub fn builder(
    ) -> UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItemBuilder {
        <UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItemBuilder {
    name: Option<String>,
    amount: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItemBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItemBuilder::name)
    /// - [`amount`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<
        UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItem,
        BuildError,
    > {
        Ok(
            UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemDeductionsItem {
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
                amount: self
                    .amount
                    .ok_or_else(|| BuildError::missing_field("amount"))?,
            },
        )
    }
}
