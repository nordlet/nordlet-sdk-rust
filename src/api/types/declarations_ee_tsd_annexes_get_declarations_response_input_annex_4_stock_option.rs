pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOption {
    /// `sale`: the option was sold (4081 – 4083); `exercise`: the shares were acquired (4081 – 4082 – 4083)
    pub event: EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionEvent,
    /// 4081: market price
    #[serde(rename = "marketPrice")]
    #[serde(default)]
    pub market_price: String,
    /// 4082: exercise price, for `exercise` only
    #[serde(rename = "exercisePrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercise_price: Option<String>,
    /// 4083: option premium
    #[serde(default)]
    pub premium: String,
}

impl EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOption {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionBuilder {
        <EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionBuilder {
    event: Option<EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionEvent>,
    market_price: Option<String>,
    exercise_price: Option<String>,
    premium: Option<String>,
}

impl EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionBuilder {
    pub fn event(
        mut self,
        value: EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionEvent,
    ) -> Self {
        self.event = Some(value);
        self
    }

    pub fn market_price(mut self, value: impl Into<String>) -> Self {
        self.market_price = Some(value.into());
        self
    }

    pub fn exercise_price(mut self, value: impl Into<String>) -> Self {
        self.exercise_price = Some(value.into());
        self
    }

    pub fn premium(mut self, value: impl Into<String>) -> Self {
        self.premium = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOption`].
    /// This method will fail if any of the following fields are not set:
    /// - [`event`](EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionBuilder::event)
    /// - [`market_price`](EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionBuilder::market_price)
    /// - [`premium`](EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionBuilder::premium)
    pub fn build(
        self,
    ) -> Result<EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOption, BuildError> {
        Ok(EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOption {
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            market_price: self
                .market_price
                .ok_or_else(|| BuildError::missing_field("market_price"))?,
            exercise_price: self.exercise_price,
            premium: self
                .premium
                .ok_or_else(|| BuildError::missing_field("premium"))?,
        })
    }
}
