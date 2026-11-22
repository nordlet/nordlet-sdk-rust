pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GbP11DItemsListDeclarationsResponseItemsItem {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "employeeId")]
    #[serde(default)]
    pub employee_id: String,
    #[serde(rename = "taxYear")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub tax_year: f64,
    #[serde(default)]
    pub section: String,
    #[serde(rename = "class1A")]
    #[serde(default)]
    pub class1_a: bool,
    #[serde(rename = "cashEquivalent")]
    #[serde(default)]
    pub cash_equivalent: String,
    pub item: GbP11DItemsListDeclarationsResponseItemsItemItem,
}

impl GbP11DItemsListDeclarationsResponseItemsItem {
    pub fn builder() -> GbP11DItemsListDeclarationsResponseItemsItemBuilder {
        <GbP11DItemsListDeclarationsResponseItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP11DItemsListDeclarationsResponseItemsItemBuilder {
    id: Option<String>,
    employee_id: Option<String>,
    tax_year: Option<f64>,
    section: Option<String>,
    class1_a: Option<bool>,
    cash_equivalent: Option<String>,
    item: Option<GbP11DItemsListDeclarationsResponseItemsItemItem>,
}

impl GbP11DItemsListDeclarationsResponseItemsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn employee_id(mut self, value: impl Into<String>) -> Self {
        self.employee_id = Some(value.into());
        self
    }

    pub fn tax_year(mut self, value: f64) -> Self {
        self.tax_year = Some(value);
        self
    }

    pub fn section(mut self, value: impl Into<String>) -> Self {
        self.section = Some(value.into());
        self
    }

    pub fn class1_a(mut self, value: bool) -> Self {
        self.class1_a = Some(value);
        self
    }

    pub fn cash_equivalent(mut self, value: impl Into<String>) -> Self {
        self.cash_equivalent = Some(value.into());
        self
    }

    pub fn item(mut self, value: GbP11DItemsListDeclarationsResponseItemsItemItem) -> Self {
        self.item = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GbP11DItemsListDeclarationsResponseItemsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](GbP11DItemsListDeclarationsResponseItemsItemBuilder::id)
    /// - [`employee_id`](GbP11DItemsListDeclarationsResponseItemsItemBuilder::employee_id)
    /// - [`tax_year`](GbP11DItemsListDeclarationsResponseItemsItemBuilder::tax_year)
    /// - [`section`](GbP11DItemsListDeclarationsResponseItemsItemBuilder::section)
    /// - [`class1_a`](GbP11DItemsListDeclarationsResponseItemsItemBuilder::class1_a)
    /// - [`cash_equivalent`](GbP11DItemsListDeclarationsResponseItemsItemBuilder::cash_equivalent)
    /// - [`item`](GbP11DItemsListDeclarationsResponseItemsItemBuilder::item)
    pub fn build(self) -> Result<GbP11DItemsListDeclarationsResponseItemsItem, BuildError> {
        Ok(GbP11DItemsListDeclarationsResponseItemsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            employee_id: self
                .employee_id
                .ok_or_else(|| BuildError::missing_field("employee_id"))?,
            tax_year: self
                .tax_year
                .ok_or_else(|| BuildError::missing_field("tax_year"))?,
            section: self
                .section
                .ok_or_else(|| BuildError::missing_field("section"))?,
            class1_a: self
                .class1_a
                .ok_or_else(|| BuildError::missing_field("class1_a"))?,
            cash_equivalent: self
                .cash_equivalent
                .ok_or_else(|| BuildError::missing_field("cash_equivalent"))?,
            item: self.item.ok_or_else(|| BuildError::missing_field("item"))?,
        })
    }
}
