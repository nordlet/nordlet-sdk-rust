pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbReturnFactsGetDeclarationsResponseFactsBalancingCharges {
    #[serde(rename = "fullExpensing")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_expensing: Option<String>,
    #[serde(rename = "specialRatePool")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_rate_pool: Option<String>,
    #[serde(rename = "mainPool")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main_pool: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
}

impl GbReturnFactsGetDeclarationsResponseFactsBalancingCharges {
    pub fn builder() -> GbReturnFactsGetDeclarationsResponseFactsBalancingChargesBuilder {
        <GbReturnFactsGetDeclarationsResponseFactsBalancingChargesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbReturnFactsGetDeclarationsResponseFactsBalancingChargesBuilder {
    full_expensing: Option<String>,
    special_rate_pool: Option<String>,
    main_pool: Option<String>,
    other: Option<String>,
}

impl GbReturnFactsGetDeclarationsResponseFactsBalancingChargesBuilder {
    pub fn full_expensing(mut self, value: impl Into<String>) -> Self {
        self.full_expensing = Some(value.into());
        self
    }

    pub fn special_rate_pool(mut self, value: impl Into<String>) -> Self {
        self.special_rate_pool = Some(value.into());
        self
    }

    pub fn main_pool(mut self, value: impl Into<String>) -> Self {
        self.main_pool = Some(value.into());
        self
    }

    pub fn other(mut self, value: impl Into<String>) -> Self {
        self.other = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GbReturnFactsGetDeclarationsResponseFactsBalancingCharges`].
    pub fn build(
        self,
    ) -> Result<GbReturnFactsGetDeclarationsResponseFactsBalancingCharges, BuildError> {
        Ok(GbReturnFactsGetDeclarationsResponseFactsBalancingCharges {
            full_expensing: self.full_expensing,
            special_rate_pool: self.special_rate_pool,
            main_pool: self.main_pool,
            other: self.other,
        })
    }
}
