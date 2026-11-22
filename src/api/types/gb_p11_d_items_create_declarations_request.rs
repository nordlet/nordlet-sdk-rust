pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GbP11DItemsCreateDeclarationsRequest {
    #[serde(rename = "employeeId")]
    #[serde(default)]
    pub employee_id: String,
    #[serde(rename = "taxYear")]
    #[serde(default)]
    pub tax_year: i64,
    pub item: GbP11DItemsCreateDeclarationsRequestItem,
}

impl GbP11DItemsCreateDeclarationsRequest {
    pub fn builder() -> GbP11DItemsCreateDeclarationsRequestBuilder {
        <GbP11DItemsCreateDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP11DItemsCreateDeclarationsRequestBuilder {
    employee_id: Option<String>,
    tax_year: Option<i64>,
    item: Option<GbP11DItemsCreateDeclarationsRequestItem>,
}

impl GbP11DItemsCreateDeclarationsRequestBuilder {
    pub fn employee_id(mut self, value: impl Into<String>) -> Self {
        self.employee_id = Some(value.into());
        self
    }

    pub fn tax_year(mut self, value: i64) -> Self {
        self.tax_year = Some(value);
        self
    }

    pub fn item(mut self, value: GbP11DItemsCreateDeclarationsRequestItem) -> Self {
        self.item = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GbP11DItemsCreateDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`employee_id`](GbP11DItemsCreateDeclarationsRequestBuilder::employee_id)
    /// - [`tax_year`](GbP11DItemsCreateDeclarationsRequestBuilder::tax_year)
    /// - [`item`](GbP11DItemsCreateDeclarationsRequestBuilder::item)
    pub fn build(self) -> Result<GbP11DItemsCreateDeclarationsRequest, BuildError> {
        Ok(GbP11DItemsCreateDeclarationsRequest {
            employee_id: self
                .employee_id
                .ok_or_else(|| BuildError::missing_field("employee_id"))?,
            tax_year: self
                .tax_year
                .ok_or_else(|| BuildError::missing_field("tax_year"))?,
            item: self.item.ok_or_else(|| BuildError::missing_field("item"))?,
        })
    }
}
