pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgreementsExpectedInvoicesAgreementsResponsePeriodsItem {
    #[serde(rename = "periodStart")]
    #[serde(default)]
    pub period_start: String,
    #[serde(rename = "periodEnd")]
    #[serde(default)]
    pub period_end: String,
    #[serde(rename = "expectedNet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_net: Option<String>,
    #[serde(default)]
    pub missing: bool,
    #[serde(rename = "purchaseInvoices")]
    #[serde(default)]
    pub purchase_invoices:
        Vec<AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItem>,
}

impl AgreementsExpectedInvoicesAgreementsResponsePeriodsItem {
    pub fn builder() -> AgreementsExpectedInvoicesAgreementsResponsePeriodsItemBuilder {
        <AgreementsExpectedInvoicesAgreementsResponsePeriodsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsExpectedInvoicesAgreementsResponsePeriodsItemBuilder {
    period_start: Option<String>,
    period_end: Option<String>,
    expected_net: Option<String>,
    missing: Option<bool>,
    purchase_invoices:
        Option<Vec<AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItem>>,
}

impl AgreementsExpectedInvoicesAgreementsResponsePeriodsItemBuilder {
    pub fn period_start(mut self, value: impl Into<String>) -> Self {
        self.period_start = Some(value.into());
        self
    }

    pub fn period_end(mut self, value: impl Into<String>) -> Self {
        self.period_end = Some(value.into());
        self
    }

    pub fn expected_net(mut self, value: impl Into<String>) -> Self {
        self.expected_net = Some(value.into());
        self
    }

    pub fn missing(mut self, value: bool) -> Self {
        self.missing = Some(value);
        self
    }

    pub fn purchase_invoices(
        mut self,
        value: Vec<AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItem>,
    ) -> Self {
        self.purchase_invoices = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgreementsExpectedInvoicesAgreementsResponsePeriodsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`period_start`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemBuilder::period_start)
    /// - [`period_end`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemBuilder::period_end)
    /// - [`missing`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemBuilder::missing)
    /// - [`purchase_invoices`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemBuilder::purchase_invoices)
    pub fn build(
        self,
    ) -> Result<AgreementsExpectedInvoicesAgreementsResponsePeriodsItem, BuildError> {
        Ok(AgreementsExpectedInvoicesAgreementsResponsePeriodsItem {
            period_start: self
                .period_start
                .ok_or_else(|| BuildError::missing_field("period_start"))?,
            period_end: self
                .period_end
                .ok_or_else(|| BuildError::missing_field("period_end"))?,
            expected_net: self.expected_net,
            missing: self
                .missing
                .ok_or_else(|| BuildError::missing_field("missing"))?,
            purchase_invoices: self
                .purchase_invoices
                .ok_or_else(|| BuildError::missing_field("purchase_invoices"))?,
        })
    }
}
