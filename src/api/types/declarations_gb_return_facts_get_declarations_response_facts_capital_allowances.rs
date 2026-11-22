pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbReturnFactsGetDeclarationsResponseFactsCapitalAllowances {
    #[serde(rename = "fullExpensing")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_expensing: Option<String>,
    #[serde(rename = "annualInvestmentAllowance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annual_investment_allowance: Option<String>,
    #[serde(rename = "specialRatePool")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_rate_pool: Option<String>,
    #[serde(rename = "mainPool")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main_pool: Option<String>,
    #[serde(rename = "structuresAndBuildings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structures_and_buildings: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
}

impl GbReturnFactsGetDeclarationsResponseFactsCapitalAllowances {
    pub fn builder() -> GbReturnFactsGetDeclarationsResponseFactsCapitalAllowancesBuilder {
        <GbReturnFactsGetDeclarationsResponseFactsCapitalAllowancesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbReturnFactsGetDeclarationsResponseFactsCapitalAllowancesBuilder {
    full_expensing: Option<String>,
    annual_investment_allowance: Option<String>,
    special_rate_pool: Option<String>,
    main_pool: Option<String>,
    structures_and_buildings: Option<String>,
    other: Option<String>,
}

impl GbReturnFactsGetDeclarationsResponseFactsCapitalAllowancesBuilder {
    pub fn full_expensing(mut self, value: impl Into<String>) -> Self {
        self.full_expensing = Some(value.into());
        self
    }

    pub fn annual_investment_allowance(mut self, value: impl Into<String>) -> Self {
        self.annual_investment_allowance = Some(value.into());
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

    pub fn structures_and_buildings(mut self, value: impl Into<String>) -> Self {
        self.structures_and_buildings = Some(value.into());
        self
    }

    pub fn other(mut self, value: impl Into<String>) -> Self {
        self.other = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GbReturnFactsGetDeclarationsResponseFactsCapitalAllowances`].
    pub fn build(
        self,
    ) -> Result<GbReturnFactsGetDeclarationsResponseFactsCapitalAllowances, BuildError> {
        Ok(GbReturnFactsGetDeclarationsResponseFactsCapitalAllowances {
            full_expensing: self.full_expensing,
            annual_investment_allowance: self.annual_investment_allowance,
            special_rate_pool: self.special_rate_pool,
            main_pool: self.main_pool,
            structures_and_buildings: self.structures_and_buildings,
            other: self.other,
        })
    }
}
