pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsSalesTaxGetDeclarationsResponseJurisdictionsItem {
    #[serde(default)]
    pub jurisdiction: String,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub documents: f64,
    #[serde(rename = "taxableSales")]
    #[serde(default)]
    pub taxable_sales: String,
    #[serde(rename = "exemptSales")]
    #[serde(default)]
    pub exempt_sales: String,
    #[serde(rename = "salesTax")]
    #[serde(default)]
    pub sales_tax: String,
}

impl UsSalesTaxGetDeclarationsResponseJurisdictionsItem {
    pub fn builder() -> UsSalesTaxGetDeclarationsResponseJurisdictionsItemBuilder {
        <UsSalesTaxGetDeclarationsResponseJurisdictionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsSalesTaxGetDeclarationsResponseJurisdictionsItemBuilder {
    jurisdiction: Option<String>,
    documents: Option<f64>,
    taxable_sales: Option<String>,
    exempt_sales: Option<String>,
    sales_tax: Option<String>,
}

impl UsSalesTaxGetDeclarationsResponseJurisdictionsItemBuilder {
    pub fn jurisdiction(mut self, value: impl Into<String>) -> Self {
        self.jurisdiction = Some(value.into());
        self
    }

    pub fn documents(mut self, value: f64) -> Self {
        self.documents = Some(value);
        self
    }

    pub fn taxable_sales(mut self, value: impl Into<String>) -> Self {
        self.taxable_sales = Some(value.into());
        self
    }

    pub fn exempt_sales(mut self, value: impl Into<String>) -> Self {
        self.exempt_sales = Some(value.into());
        self
    }

    pub fn sales_tax(mut self, value: impl Into<String>) -> Self {
        self.sales_tax = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsSalesTaxGetDeclarationsResponseJurisdictionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`jurisdiction`](UsSalesTaxGetDeclarationsResponseJurisdictionsItemBuilder::jurisdiction)
    /// - [`documents`](UsSalesTaxGetDeclarationsResponseJurisdictionsItemBuilder::documents)
    /// - [`taxable_sales`](UsSalesTaxGetDeclarationsResponseJurisdictionsItemBuilder::taxable_sales)
    /// - [`exempt_sales`](UsSalesTaxGetDeclarationsResponseJurisdictionsItemBuilder::exempt_sales)
    /// - [`sales_tax`](UsSalesTaxGetDeclarationsResponseJurisdictionsItemBuilder::sales_tax)
    pub fn build(self) -> Result<UsSalesTaxGetDeclarationsResponseJurisdictionsItem, BuildError> {
        Ok(UsSalesTaxGetDeclarationsResponseJurisdictionsItem {
            jurisdiction: self
                .jurisdiction
                .ok_or_else(|| BuildError::missing_field("jurisdiction"))?,
            documents: self
                .documents
                .ok_or_else(|| BuildError::missing_field("documents"))?,
            taxable_sales: self
                .taxable_sales
                .ok_or_else(|| BuildError::missing_field("taxable_sales"))?,
            exempt_sales: self
                .exempt_sales
                .ok_or_else(|| BuildError::missing_field("exempt_sales"))?,
            sales_tax: self
                .sales_tax
                .ok_or_else(|| BuildError::missing_field("sales_tax"))?,
        })
    }
}
