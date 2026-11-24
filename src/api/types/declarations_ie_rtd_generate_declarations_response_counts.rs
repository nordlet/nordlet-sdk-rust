pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IeRtdGenerateDeclarationsResponseCounts {
    #[serde(rename = "salesInvoices")]
    #[serde(default)]
    pub sales_invoices: i64,
    #[serde(rename = "purchaseInvoices")]
    #[serde(default)]
    pub purchase_invoices: i64,
}

impl IeRtdGenerateDeclarationsResponseCounts {
    pub fn builder() -> IeRtdGenerateDeclarationsResponseCountsBuilder {
        <IeRtdGenerateDeclarationsResponseCountsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IeRtdGenerateDeclarationsResponseCountsBuilder {
    sales_invoices: Option<i64>,
    purchase_invoices: Option<i64>,
}

impl IeRtdGenerateDeclarationsResponseCountsBuilder {
    pub fn sales_invoices(mut self, value: i64) -> Self {
        self.sales_invoices = Some(value);
        self
    }

    pub fn purchase_invoices(mut self, value: i64) -> Self {
        self.purchase_invoices = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`IeRtdGenerateDeclarationsResponseCounts`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sales_invoices`](IeRtdGenerateDeclarationsResponseCountsBuilder::sales_invoices)
    /// - [`purchase_invoices`](IeRtdGenerateDeclarationsResponseCountsBuilder::purchase_invoices)
    pub fn build(self) -> Result<IeRtdGenerateDeclarationsResponseCounts, BuildError> {
        Ok(IeRtdGenerateDeclarationsResponseCounts {
            sales_invoices: self
                .sales_invoices
                .ok_or_else(|| BuildError::missing_field("sales_invoices"))?,
            purchase_invoices: self
                .purchase_invoices
                .ok_or_else(|| BuildError::missing_field("purchase_invoices"))?,
        })
    }
}
