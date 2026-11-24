pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItem {
    #[serde(rename = "paymentType")]
    #[serde(default)]
    pub payment_type: String,
    #[serde(default)]
    pub amount: String,
}

impl ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItem {
    pub fn builder() -> ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItemBuilder {
        <ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItemBuilder {
    payment_type: Option<String>,
    amount: Option<String>,
}

impl ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItemBuilder {
    pub fn payment_type(mut self, value: impl Into<String>) -> Self {
        self.payment_type = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`payment_type`](ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItemBuilder::payment_type)
    /// - [`amount`](ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItem, BuildError> {
        Ok(ItTfrAccrualComputeDeclarationsResponseRowsItemLeftOutItem {
            payment_type: self
                .payment_type
                .ok_or_else(|| BuildError::missing_field("payment_type"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
