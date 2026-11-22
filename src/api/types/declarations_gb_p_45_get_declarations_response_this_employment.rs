pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbP45GetDeclarationsResponseThisEmployment {
    #[serde(rename = "totalPay")]
    #[serde(default)]
    pub total_pay: String,
    #[serde(rename = "totalTax")]
    #[serde(default)]
    pub total_tax: String,
}

impl GbP45GetDeclarationsResponseThisEmployment {
    pub fn builder() -> GbP45GetDeclarationsResponseThisEmploymentBuilder {
        <GbP45GetDeclarationsResponseThisEmploymentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP45GetDeclarationsResponseThisEmploymentBuilder {
    total_pay: Option<String>,
    total_tax: Option<String>,
}

impl GbP45GetDeclarationsResponseThisEmploymentBuilder {
    pub fn total_pay(mut self, value: impl Into<String>) -> Self {
        self.total_pay = Some(value.into());
        self
    }

    pub fn total_tax(mut self, value: impl Into<String>) -> Self {
        self.total_tax = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GbP45GetDeclarationsResponseThisEmployment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`total_pay`](GbP45GetDeclarationsResponseThisEmploymentBuilder::total_pay)
    /// - [`total_tax`](GbP45GetDeclarationsResponseThisEmploymentBuilder::total_tax)
    pub fn build(self) -> Result<GbP45GetDeclarationsResponseThisEmployment, BuildError> {
        Ok(GbP45GetDeclarationsResponseThisEmployment {
            total_pay: self
                .total_pay
                .ok_or_else(|| BuildError::missing_field("total_pay"))?,
            total_tax: self
                .total_tax
                .ok_or_else(|| BuildError::missing_field("total_tax"))?,
        })
    }
}
