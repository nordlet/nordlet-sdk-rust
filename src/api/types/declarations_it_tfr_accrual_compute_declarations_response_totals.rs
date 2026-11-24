pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ItTfrAccrualComputeDeclarationsResponseTotals {
    #[serde(default)]
    pub kept: String,
    #[serde(rename = "paidOut")]
    #[serde(default)]
    pub paid_out: String,
    #[serde(default)]
    pub accrual: String,
}

impl ItTfrAccrualComputeDeclarationsResponseTotals {
    pub fn builder() -> ItTfrAccrualComputeDeclarationsResponseTotalsBuilder {
        <ItTfrAccrualComputeDeclarationsResponseTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrAccrualComputeDeclarationsResponseTotalsBuilder {
    kept: Option<String>,
    paid_out: Option<String>,
    accrual: Option<String>,
}

impl ItTfrAccrualComputeDeclarationsResponseTotalsBuilder {
    pub fn kept(mut self, value: impl Into<String>) -> Self {
        self.kept = Some(value.into());
        self
    }

    pub fn paid_out(mut self, value: impl Into<String>) -> Self {
        self.paid_out = Some(value.into());
        self
    }

    pub fn accrual(mut self, value: impl Into<String>) -> Self {
        self.accrual = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ItTfrAccrualComputeDeclarationsResponseTotals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kept`](ItTfrAccrualComputeDeclarationsResponseTotalsBuilder::kept)
    /// - [`paid_out`](ItTfrAccrualComputeDeclarationsResponseTotalsBuilder::paid_out)
    /// - [`accrual`](ItTfrAccrualComputeDeclarationsResponseTotalsBuilder::accrual)
    pub fn build(self) -> Result<ItTfrAccrualComputeDeclarationsResponseTotals, BuildError> {
        Ok(ItTfrAccrualComputeDeclarationsResponseTotals {
            kept: self.kept.ok_or_else(|| BuildError::missing_field("kept"))?,
            paid_out: self
                .paid_out
                .ok_or_else(|| BuildError::missing_field("paid_out"))?,
            accrual: self
                .accrual
                .ok_or_else(|| BuildError::missing_field("accrual"))?,
        })
    }
}
