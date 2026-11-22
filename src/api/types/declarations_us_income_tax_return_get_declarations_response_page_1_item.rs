pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsIncomeTaxReturnGetDeclarationsResponsePage1Item {
    #[serde(default)]
    pub line: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub amount: String,
}

impl UsIncomeTaxReturnGetDeclarationsResponsePage1Item {
    pub fn builder() -> UsIncomeTaxReturnGetDeclarationsResponsePage1ItemBuilder {
        <UsIncomeTaxReturnGetDeclarationsResponsePage1ItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsIncomeTaxReturnGetDeclarationsResponsePage1ItemBuilder {
    line: Option<String>,
    label: Option<String>,
    amount: Option<String>,
}

impl UsIncomeTaxReturnGetDeclarationsResponsePage1ItemBuilder {
    pub fn line(mut self, value: impl Into<String>) -> Self {
        self.line = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsIncomeTaxReturnGetDeclarationsResponsePage1Item`].
    /// This method will fail if any of the following fields are not set:
    /// - [`line`](UsIncomeTaxReturnGetDeclarationsResponsePage1ItemBuilder::line)
    /// - [`label`](UsIncomeTaxReturnGetDeclarationsResponsePage1ItemBuilder::label)
    /// - [`amount`](UsIncomeTaxReturnGetDeclarationsResponsePage1ItemBuilder::amount)
    pub fn build(self) -> Result<UsIncomeTaxReturnGetDeclarationsResponsePage1Item, BuildError> {
        Ok(UsIncomeTaxReturnGetDeclarationsResponsePage1Item {
            line: self.line.ok_or_else(|| BuildError::missing_field("line"))?,
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
