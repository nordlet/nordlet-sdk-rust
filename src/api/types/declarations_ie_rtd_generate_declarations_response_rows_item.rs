pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IeRtdGenerateDeclarationsResponseRowsItem {
    #[serde(default)]
    pub rate: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub supplies: String,
    #[serde(default)]
    pub acquisitions: String,
    #[serde(rename = "purchasesResale")]
    #[serde(default)]
    pub purchases_resale: String,
    #[serde(rename = "purchasesNonResale")]
    #[serde(default)]
    pub purchases_non_resale: String,
}

impl IeRtdGenerateDeclarationsResponseRowsItem {
    pub fn builder() -> IeRtdGenerateDeclarationsResponseRowsItemBuilder {
        <IeRtdGenerateDeclarationsResponseRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IeRtdGenerateDeclarationsResponseRowsItemBuilder {
    rate: Option<String>,
    label: Option<String>,
    supplies: Option<String>,
    acquisitions: Option<String>,
    purchases_resale: Option<String>,
    purchases_non_resale: Option<String>,
}

impl IeRtdGenerateDeclarationsResponseRowsItemBuilder {
    pub fn rate(mut self, value: impl Into<String>) -> Self {
        self.rate = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn supplies(mut self, value: impl Into<String>) -> Self {
        self.supplies = Some(value.into());
        self
    }

    pub fn acquisitions(mut self, value: impl Into<String>) -> Self {
        self.acquisitions = Some(value.into());
        self
    }

    pub fn purchases_resale(mut self, value: impl Into<String>) -> Self {
        self.purchases_resale = Some(value.into());
        self
    }

    pub fn purchases_non_resale(mut self, value: impl Into<String>) -> Self {
        self.purchases_non_resale = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`IeRtdGenerateDeclarationsResponseRowsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rate`](IeRtdGenerateDeclarationsResponseRowsItemBuilder::rate)
    /// - [`label`](IeRtdGenerateDeclarationsResponseRowsItemBuilder::label)
    /// - [`supplies`](IeRtdGenerateDeclarationsResponseRowsItemBuilder::supplies)
    /// - [`acquisitions`](IeRtdGenerateDeclarationsResponseRowsItemBuilder::acquisitions)
    /// - [`purchases_resale`](IeRtdGenerateDeclarationsResponseRowsItemBuilder::purchases_resale)
    /// - [`purchases_non_resale`](IeRtdGenerateDeclarationsResponseRowsItemBuilder::purchases_non_resale)
    pub fn build(self) -> Result<IeRtdGenerateDeclarationsResponseRowsItem, BuildError> {
        Ok(IeRtdGenerateDeclarationsResponseRowsItem {
            rate: self.rate.ok_or_else(|| BuildError::missing_field("rate"))?,
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            supplies: self
                .supplies
                .ok_or_else(|| BuildError::missing_field("supplies"))?,
            acquisitions: self
                .acquisitions
                .ok_or_else(|| BuildError::missing_field("acquisitions"))?,
            purchases_resale: self
                .purchases_resale
                .ok_or_else(|| BuildError::missing_field("purchases_resale"))?,
            purchases_non_resale: self
                .purchases_non_resale
                .ok_or_else(|| BuildError::missing_field("purchases_non_resale"))?,
        })
    }
}
