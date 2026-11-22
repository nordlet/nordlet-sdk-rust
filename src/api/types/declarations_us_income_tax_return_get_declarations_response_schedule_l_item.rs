pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsIncomeTaxReturnGetDeclarationsResponseScheduleLItem {
    #[serde(default)]
    pub line: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub beginning: String,
    #[serde(default)]
    pub end: String,
}

impl UsIncomeTaxReturnGetDeclarationsResponseScheduleLItem {
    pub fn builder() -> UsIncomeTaxReturnGetDeclarationsResponseScheduleLItemBuilder {
        <UsIncomeTaxReturnGetDeclarationsResponseScheduleLItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsIncomeTaxReturnGetDeclarationsResponseScheduleLItemBuilder {
    line: Option<String>,
    label: Option<String>,
    beginning: Option<String>,
    end: Option<String>,
}

impl UsIncomeTaxReturnGetDeclarationsResponseScheduleLItemBuilder {
    pub fn line(mut self, value: impl Into<String>) -> Self {
        self.line = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn beginning(mut self, value: impl Into<String>) -> Self {
        self.beginning = Some(value.into());
        self
    }

    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsIncomeTaxReturnGetDeclarationsResponseScheduleLItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`line`](UsIncomeTaxReturnGetDeclarationsResponseScheduleLItemBuilder::line)
    /// - [`label`](UsIncomeTaxReturnGetDeclarationsResponseScheduleLItemBuilder::label)
    /// - [`beginning`](UsIncomeTaxReturnGetDeclarationsResponseScheduleLItemBuilder::beginning)
    /// - [`end`](UsIncomeTaxReturnGetDeclarationsResponseScheduleLItemBuilder::end)
    pub fn build(
        self,
    ) -> Result<UsIncomeTaxReturnGetDeclarationsResponseScheduleLItem, BuildError> {
        Ok(UsIncomeTaxReturnGetDeclarationsResponseScheduleLItem {
            line: self.line.ok_or_else(|| BuildError::missing_field("line"))?,
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            beginning: self
                .beginning
                .ok_or_else(|| BuildError::missing_field("beginning"))?,
            end: self.end.ok_or_else(|| BuildError::missing_field("end"))?,
        })
    }
}
