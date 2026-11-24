pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItem {
    #[serde(default)]
    pub number: i64,
    #[serde(rename = "dueDate")]
    #[serde(default)]
    pub due_date: NaiveDate,
    #[serde(default)]
    pub amount: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest: Option<String>,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItem {
    pub fn builder() -> ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItemBuilder {
        <ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItemBuilder {
    number: Option<i64>,
    due_date: Option<NaiveDate>,
    amount: Option<String>,
    interest: Option<String>,
}

impl ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItemBuilder {
    pub fn number(mut self, value: i64) -> Self {
        self.number = Some(value);
        self
    }

    pub fn due_date(mut self, value: NaiveDate) -> Self {
        self.due_date = Some(value);
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn interest(mut self, value: impl Into<String>) -> Self {
        self.interest = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`number`](ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItemBuilder::number)
    /// - [`due_date`](ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItemBuilder::due_date)
    /// - [`amount`](ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItem, BuildError> {
        Ok(
            ItInailAutoliquidazioneComputeDeclarationsResponseInstalmentsItem {
                number: self
                    .number
                    .ok_or_else(|| BuildError::missing_field("number"))?,
                due_date: self
                    .due_date
                    .ok_or_else(|| BuildError::missing_field("due_date"))?,
                amount: self
                    .amount
                    .ok_or_else(|| BuildError::missing_field("amount"))?,
                interest: self.interest,
            },
        )
    }
}
