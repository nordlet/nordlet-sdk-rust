pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItem {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "documentNumber")]
    #[serde(default)]
    pub document_number: String,
    #[serde(rename = "documentDate")]
    #[serde(default)]
    pub document_date: NaiveDate,
    pub status: AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemStatus,
    pub r#type: AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemType,
    #[serde(rename = "netTotal")]
    #[serde(default)]
    pub net_total: String,
    #[serde(default)]
    pub currency: String,
}

impl AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItem {
    pub fn builder(
    ) -> AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder {
        <AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder {
    id: Option<String>,
    document_number: Option<String>,
    document_date: Option<NaiveDate>,
    status:
        Option<AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemStatus>,
    r#type: Option<AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemType>,
    net_total: Option<String>,
    currency: Option<String>,
}

impl AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn document_number(mut self, value: impl Into<String>) -> Self {
        self.document_number = Some(value.into());
        self
    }

    pub fn document_date(mut self, value: NaiveDate) -> Self {
        self.document_date = Some(value);
        self
    }

    pub fn status(
        mut self,
        value: AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemStatus,
    ) -> Self {
        self.status = Some(value);
        self
    }

    pub fn r#type(
        mut self,
        value: AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn net_total(mut self, value: impl Into<String>) -> Self {
        self.net_total = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder::id)
    /// - [`document_number`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder::document_number)
    /// - [`document_date`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder::document_date)
    /// - [`status`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder::status)
    /// - [`r#type`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder::r#type)
    /// - [`net_total`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder::net_total)
    /// - [`currency`](AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemBuilder::currency)
    pub fn build(
        self,
    ) -> Result<
        AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItem,
        BuildError,
    > {
        Ok(
            AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItem {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                document_number: self
                    .document_number
                    .ok_or_else(|| BuildError::missing_field("document_number"))?,
                document_date: self
                    .document_date
                    .ok_or_else(|| BuildError::missing_field("document_date"))?,
                status: self
                    .status
                    .ok_or_else(|| BuildError::missing_field("status"))?,
                r#type: self
                    .r#type
                    .ok_or_else(|| BuildError::missing_field("r#type"))?,
                net_total: self
                    .net_total
                    .ok_or_else(|| BuildError::missing_field("net_total"))?,
                currency: self
                    .currency
                    .ok_or_else(|| BuildError::missing_field("currency"))?,
            },
        )
    }
}
