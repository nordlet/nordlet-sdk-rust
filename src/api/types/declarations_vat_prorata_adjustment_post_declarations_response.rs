pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VatProrataAdjustmentPostDeclarationsResponse {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub date: NaiveDate,
    #[serde(rename = "fiscalYear")]
    #[serde(default)]
    pub fiscal_year: i64,
    #[serde(rename = "definitivePercent")]
    #[serde(default)]
    pub definitive_percent: String,
    #[serde(default)]
    pub amount: String,
}

impl VatProrataAdjustmentPostDeclarationsResponse {
    pub fn builder() -> VatProrataAdjustmentPostDeclarationsResponseBuilder {
        <VatProrataAdjustmentPostDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VatProrataAdjustmentPostDeclarationsResponseBuilder {
    id: Option<String>,
    date: Option<NaiveDate>,
    fiscal_year: Option<i64>,
    definitive_percent: Option<String>,
    amount: Option<String>,
}

impl VatProrataAdjustmentPostDeclarationsResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn date(mut self, value: NaiveDate) -> Self {
        self.date = Some(value);
        self
    }

    pub fn fiscal_year(mut self, value: i64) -> Self {
        self.fiscal_year = Some(value);
        self
    }

    pub fn definitive_percent(mut self, value: impl Into<String>) -> Self {
        self.definitive_percent = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`VatProrataAdjustmentPostDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](VatProrataAdjustmentPostDeclarationsResponseBuilder::id)
    /// - [`date`](VatProrataAdjustmentPostDeclarationsResponseBuilder::date)
    /// - [`fiscal_year`](VatProrataAdjustmentPostDeclarationsResponseBuilder::fiscal_year)
    /// - [`definitive_percent`](VatProrataAdjustmentPostDeclarationsResponseBuilder::definitive_percent)
    /// - [`amount`](VatProrataAdjustmentPostDeclarationsResponseBuilder::amount)
    pub fn build(self) -> Result<VatProrataAdjustmentPostDeclarationsResponse, BuildError> {
        Ok(VatProrataAdjustmentPostDeclarationsResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
            fiscal_year: self
                .fiscal_year
                .ok_or_else(|| BuildError::missing_field("fiscal_year"))?,
            definitive_percent: self
                .definitive_percent
                .ok_or_else(|| BuildError::missing_field("definitive_percent"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
