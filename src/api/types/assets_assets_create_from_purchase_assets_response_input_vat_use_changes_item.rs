pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItem {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub percent: String,
    pub reason: AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItemReason,
}

impl AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItem {
    pub fn builder() -> AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItemBuilder {
        <AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItemBuilder {
    year: Option<i64>,
    percent: Option<String>,
    reason: Option<AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItemReason>,
}

impl AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItemBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn percent(mut self, value: impl Into<String>) -> Self {
        self.percent = Some(value.into());
        self
    }

    pub fn reason(
        mut self,
        value: AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItemReason,
    ) -> Self {
        self.reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItemBuilder::year)
    /// - [`percent`](AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItemBuilder::percent)
    /// - [`reason`](AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItemBuilder::reason)
    pub fn build(
        self,
    ) -> Result<AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItem, BuildError> {
        Ok(
            AssetsCreateFromPurchaseAssetsResponseInputVatUseChangesItem {
                year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
                percent: self
                    .percent
                    .ok_or_else(|| BuildError::missing_field("percent"))?,
                reason: self
                    .reason
                    .ok_or_else(|| BuildError::missing_field("reason"))?,
            },
        )
    }
}
