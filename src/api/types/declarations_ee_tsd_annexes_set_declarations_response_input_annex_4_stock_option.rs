pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOption {
    /// `sale`: the option was sold (4081 – 4083); `exercise`: the shares were acquired (4081 – 4082 – 4083)
    pub event: EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOptionEvent,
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

impl EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOption {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOptionBuilder {
        <EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOptionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOptionBuilder {
    event: Option<EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOptionEvent>,
    market_price: Option<String>,
    exercise_price: Option<String>,
    premium: Option<String>,
}

impl EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOptionBuilder {
    pub fn event(
        mut self,
        value: EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOptionEvent,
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

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOption`].
    /// This method will fail if any of the following fields are not set:
    /// - [`event`](EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOptionBuilder::event)
    /// - [`market_price`](EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOptionBuilder::market_price)
    /// - [`premium`](EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOptionBuilder::premium)
    pub fn build(
        self,
    ) -> Result<EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOption, BuildError> {
        Ok(EeTsdAnnexesSetDeclarationsResponseInputAnnex4StockOption {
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
