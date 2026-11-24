pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItem {
    #[serde(default)]
    pub month: i64,
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub amount: String,
}

impl EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItem {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItemBuilder {
        <EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItemBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItemBuilder {
    month: Option<i64>,
    year: Option<i64>,
    amount: Option<String>,
}

impl EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItemBuilder {
    pub fn month(mut self, value: i64) -> Self {
        self.month = Some(value);
        self
    }

    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`month`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItemBuilder::month)
    /// - [`year`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItemBuilder::year)
    /// - [`amount`](EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItem, BuildError> {
        Ok(
            EeTsdAnnexesGetDeclarationsResponseAnnexesAnnex6ReductionsItem {
                month: self
                    .month
                    .ok_or_else(|| BuildError::missing_field("month"))?,
                year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
                amount: self
                    .amount
                    .ok_or_else(|| BuildError::missing_field("amount"))?,
            },
        )
    }
}
