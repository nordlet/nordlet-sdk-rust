pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AssetsCreateFromPurchaseAssetsRequest {
    #[serde(rename = "purchaseInvoiceLineId")]
    #[serde(default)]
    pub purchase_invoice_line_id: String,
    #[serde(rename = "groupId")]
    #[serde(default)]
    pub group_id: String,
    #[serde(default)]
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "depreciationStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depreciation_start_date: Option<NaiveDate>,
    #[serde(rename = "acquisitionCost")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquisition_cost: Option<String>,
    #[serde(rename = "salvageValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salvage_value: Option<String>,
    #[serde(rename = "usefulLifeMonths")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub useful_life_months: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<AssetsCreateFromPurchaseAssetsRequestDocumentsItem>>,
}

impl AssetsCreateFromPurchaseAssetsRequest {
    pub fn builder() -> AssetsCreateFromPurchaseAssetsRequestBuilder {
        <AssetsCreateFromPurchaseAssetsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssetsCreateFromPurchaseAssetsRequestBuilder {
    purchase_invoice_line_id: Option<String>,
    group_id: Option<String>,
    code: Option<String>,
    name: Option<String>,
    depreciation_start_date: Option<NaiveDate>,
    acquisition_cost: Option<String>,
    salvage_value: Option<String>,
    useful_life_months: Option<i64>,
    notes: Option<String>,
    documents: Option<Vec<AssetsCreateFromPurchaseAssetsRequestDocumentsItem>>,
}

impl AssetsCreateFromPurchaseAssetsRequestBuilder {
    pub fn purchase_invoice_line_id(mut self, value: impl Into<String>) -> Self {
        self.purchase_invoice_line_id = Some(value.into());
        self
    }

    pub fn group_id(mut self, value: impl Into<String>) -> Self {
        self.group_id = Some(value.into());
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn depreciation_start_date(mut self, value: NaiveDate) -> Self {
        self.depreciation_start_date = Some(value);
        self
    }

    pub fn acquisition_cost(mut self, value: impl Into<String>) -> Self {
        self.acquisition_cost = Some(value.into());
        self
    }

    pub fn salvage_value(mut self, value: impl Into<String>) -> Self {
        self.salvage_value = Some(value.into());
        self
    }

    pub fn useful_life_months(mut self, value: i64) -> Self {
        self.useful_life_months = Some(value);
        self
    }

    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }

    pub fn documents(
        mut self,
        value: Vec<AssetsCreateFromPurchaseAssetsRequestDocumentsItem>,
    ) -> Self {
        self.documents = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AssetsCreateFromPurchaseAssetsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`purchase_invoice_line_id`](AssetsCreateFromPurchaseAssetsRequestBuilder::purchase_invoice_line_id)
    /// - [`group_id`](AssetsCreateFromPurchaseAssetsRequestBuilder::group_id)
    /// - [`code`](AssetsCreateFromPurchaseAssetsRequestBuilder::code)
    pub fn build(self) -> Result<AssetsCreateFromPurchaseAssetsRequest, BuildError> {
        Ok(AssetsCreateFromPurchaseAssetsRequest {
            purchase_invoice_line_id: self
                .purchase_invoice_line_id
                .ok_or_else(|| BuildError::missing_field("purchase_invoice_line_id"))?,
            group_id: self
                .group_id
                .ok_or_else(|| BuildError::missing_field("group_id"))?,
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            name: self.name,
            depreciation_start_date: self.depreciation_start_date,
            acquisition_cost: self.acquisition_cost,
            salvage_value: self.salvage_value,
            useful_life_months: self.useful_life_months,
            notes: self.notes,
            documents: self.documents,
        })
    }
}
