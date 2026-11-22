pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItem {
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub month: f64,
    #[serde(rename = "taxPaid")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_paid: Option<String>,
    #[serde(rename = "taxWithheld")]
    #[serde(default)]
    pub tax_withheld: String,
}

impl UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItem {
    pub fn builder() -> UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItemBuilder {
        <UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItemBuilder {
    month: Option<f64>,
    tax_paid: Option<String>,
    tax_withheld: Option<String>,
}

impl UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItemBuilder {
    pub fn month(mut self, value: f64) -> Self {
        self.month = Some(value);
        self
    }

    pub fn tax_paid(mut self, value: impl Into<String>) -> Self {
        self.tax_paid = Some(value.into());
        self
    }

    pub fn tax_withheld(mut self, value: impl Into<String>) -> Self {
        self.tax_withheld = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`month`](UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItemBuilder::month)
    /// - [`tax_withheld`](UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItemBuilder::tax_withheld)
    pub fn build(
        self,
    ) -> Result<UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItem, BuildError> {
        Ok(
            UsDeWithholdingReconciliationGetDeclarationsResponseWorksheetItem {
                month: self
                    .month
                    .ok_or_else(|| BuildError::missing_field("month"))?,
                tax_paid: self.tax_paid,
                tax_withheld: self
                    .tax_withheld
                    .ok_or_else(|| BuildError::missing_field("tax_withheld"))?,
            },
        )
    }
}
