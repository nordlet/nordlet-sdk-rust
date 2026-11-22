pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItem {
    #[serde(default)]
    pub line: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub amount: String,
}

impl UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItem {
    pub fn builder() -> UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItemBuilder {
        <UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItemBuilder {
    line: Option<String>,
    label: Option<String>,
    amount: Option<String>,
}

impl UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItemBuilder {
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

    /// Consumes the builder and constructs a [`UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`line`](UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItemBuilder::line)
    /// - [`label`](UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItemBuilder::label)
    /// - [`amount`](UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItem, BuildError> {
        Ok(UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItem {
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
