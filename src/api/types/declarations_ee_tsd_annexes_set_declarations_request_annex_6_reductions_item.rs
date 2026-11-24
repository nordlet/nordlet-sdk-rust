pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItem {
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

impl EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItem {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItemBuilder {
        <EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItemBuilder {
    month: Option<i64>,
    year: Option<i64>,
    amount: Option<String>,
}

impl EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItemBuilder {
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

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`month`](EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItemBuilder::month)
    /// - [`year`](EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItemBuilder::year)
    /// - [`amount`](EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItemBuilder::amount)
    pub fn build(
        self,
    ) -> Result<EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItem, BuildError> {
        Ok(EeTsdAnnexesSetDeclarationsRequestAnnex6ReductionsItem {
            month: self
                .month
                .ok_or_else(|| BuildError::missing_field("month"))?,
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
