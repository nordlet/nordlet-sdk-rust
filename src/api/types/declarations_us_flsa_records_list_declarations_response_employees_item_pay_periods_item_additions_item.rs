pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItem {
    #[serde(default)]
    pub name: String,
    #[serde(rename = "paymentType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_type: Option<String>,
    #[serde(default)]
    pub amount: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItem {
    pub fn builder(
    ) -> UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItemBuilder {
        <UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItemBuilder {
    name: Option<String>,
    payment_type: Option<String>,
    amount: Option<String>,
    hours: Option<String>,
}

impl UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItemBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn payment_type(mut self, value: impl Into<String>) -> Self {
        self.payment_type = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn hours(mut self, value: impl Into<String>) -> Self {
        self.hours = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItemBuilder::name)
    /// - [`amount`](UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<
        UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItem,
        BuildError,
    > {
        Ok(
            UsFlsaRecordsListDeclarationsResponseEmployeesItemPayPeriodsItemAdditionsItem {
                name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
                payment_type: self.payment_type,
                amount: self
                    .amount
                    .ok_or_else(|| BuildError::missing_field("amount"))?,
                hours: self.hours,
            },
        )
    }
}
