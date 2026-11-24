pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IeRtdGenerateDeclarationsResponseTotals {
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

impl IeRtdGenerateDeclarationsResponseTotals {
    pub fn builder() -> IeRtdGenerateDeclarationsResponseTotalsBuilder {
        <IeRtdGenerateDeclarationsResponseTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IeRtdGenerateDeclarationsResponseTotalsBuilder {
    supplies: Option<String>,
    acquisitions: Option<String>,
    purchases_resale: Option<String>,
    purchases_non_resale: Option<String>,
}

impl IeRtdGenerateDeclarationsResponseTotalsBuilder {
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

    /// Consumes the builder and constructs a [`IeRtdGenerateDeclarationsResponseTotals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`supplies`](IeRtdGenerateDeclarationsResponseTotalsBuilder::supplies)
    /// - [`acquisitions`](IeRtdGenerateDeclarationsResponseTotalsBuilder::acquisitions)
    /// - [`purchases_resale`](IeRtdGenerateDeclarationsResponseTotalsBuilder::purchases_resale)
    /// - [`purchases_non_resale`](IeRtdGenerateDeclarationsResponseTotalsBuilder::purchases_non_resale)
    pub fn build(self) -> Result<IeRtdGenerateDeclarationsResponseTotals, BuildError> {
        Ok(IeRtdGenerateDeclarationsResponseTotals {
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
