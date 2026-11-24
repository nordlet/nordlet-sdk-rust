pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItem {
    /// 6141
    #[serde(default)]
    pub month: i64,
    /// 6142
    #[serde(default)]
    pub year: i64,
    /// 6143: the amount taxed in that period whose basis fell away
    #[serde(default)]
    pub amount: String,
}

impl EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItem {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItemBuilder {
        <EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItemBuilder {
    month: Option<i64>,
    year: Option<i64>,
    amount: Option<String>,
}

impl EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItemBuilder {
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

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`month`](EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItemBuilder::month)
    /// - [`year`](EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItemBuilder::year)
    /// - [`amount`](EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItem, BuildError> {
        Ok(
            EeTsdAnnexesSetDeclarationsResponseInputAnnex6ReductionsItem {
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
