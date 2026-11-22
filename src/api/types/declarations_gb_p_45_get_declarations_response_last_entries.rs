pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GbP45GetDeclarationsResponseLastEntries {
    #[serde(rename = "weekNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub week_number: Option<f64>,
    #[serde(rename = "monthNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub month_number: Option<f64>,
    #[serde(rename = "totalPayToDate")]
    #[serde(default)]
    pub total_pay_to_date: NaiveDate,
    #[serde(rename = "totalTaxToDate")]
    #[serde(default)]
    pub total_tax_to_date: NaiveDate,
}

impl GbP45GetDeclarationsResponseLastEntries {
    pub fn builder() -> GbP45GetDeclarationsResponseLastEntriesBuilder {
        <GbP45GetDeclarationsResponseLastEntriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP45GetDeclarationsResponseLastEntriesBuilder {
    week_number: Option<f64>,
    month_number: Option<f64>,
    total_pay_to_date: Option<NaiveDate>,
    total_tax_to_date: Option<NaiveDate>,
}

impl GbP45GetDeclarationsResponseLastEntriesBuilder {
    pub fn week_number(mut self, value: f64) -> Self {
        self.week_number = Some(value);
        self
    }

    pub fn month_number(mut self, value: f64) -> Self {
        self.month_number = Some(value);
        self
    }

    pub fn total_pay_to_date(mut self, value: NaiveDate) -> Self {
        self.total_pay_to_date = Some(value);
        self
    }

    pub fn total_tax_to_date(mut self, value: NaiveDate) -> Self {
        self.total_tax_to_date = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GbP45GetDeclarationsResponseLastEntries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`total_pay_to_date`](GbP45GetDeclarationsResponseLastEntriesBuilder::total_pay_to_date)
    /// - [`total_tax_to_date`](GbP45GetDeclarationsResponseLastEntriesBuilder::total_tax_to_date)
    pub fn build(self) -> Result<GbP45GetDeclarationsResponseLastEntries, BuildError> {
        Ok(GbP45GetDeclarationsResponseLastEntries {
            week_number: self.week_number,
            month_number: self.month_number,
            total_pay_to_date: self
                .total_pay_to_date
                .ok_or_else(|| BuildError::missing_field("total_pay_to_date"))?,
            total_tax_to_date: self
                .total_tax_to_date
                .ok_or_else(|| BuildError::missing_field("total_tax_to_date"))?,
        })
    }
}
