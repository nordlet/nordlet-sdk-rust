pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbP11DItemsListDeclarationsRequest {
    #[serde(rename = "taxYear")]
    #[serde(default)]
    pub tax_year: i64,
    #[serde(rename = "employeeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_id: Option<String>,
}

impl GbP11DItemsListDeclarationsRequest {
    pub fn builder() -> GbP11DItemsListDeclarationsRequestBuilder {
        <GbP11DItemsListDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP11DItemsListDeclarationsRequestBuilder {
    tax_year: Option<i64>,
    employee_id: Option<String>,
}

impl GbP11DItemsListDeclarationsRequestBuilder {
    pub fn tax_year(mut self, value: i64) -> Self {
        self.tax_year = Some(value);
        self
    }

    pub fn employee_id(mut self, value: impl Into<String>) -> Self {
        self.employee_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GbP11DItemsListDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tax_year`](GbP11DItemsListDeclarationsRequestBuilder::tax_year)
    pub fn build(self) -> Result<GbP11DItemsListDeclarationsRequest, BuildError> {
        Ok(GbP11DItemsListDeclarationsRequest {
            tax_year: self
                .tax_year
                .ok_or_else(|| BuildError::missing_field("tax_year"))?,
            employee_id: self.employee_id,
        })
    }
}
