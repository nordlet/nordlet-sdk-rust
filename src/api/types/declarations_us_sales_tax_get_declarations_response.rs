pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsSalesTaxGetDeclarationsResponse {
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub jurisdictions: Vec<UsSalesTaxGetDeclarationsResponseJurisdictionsItem>,
    #[serde(rename = "salesTax")]
    #[serde(default)]
    pub sales_tax: String,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl UsSalesTaxGetDeclarationsResponse {
    pub fn builder() -> UsSalesTaxGetDeclarationsResponseBuilder {
        <UsSalesTaxGetDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsSalesTaxGetDeclarationsResponseBuilder {
    from: Option<String>,
    to: Option<String>,
    jurisdictions: Option<Vec<UsSalesTaxGetDeclarationsResponseJurisdictionsItem>>,
    sales_tax: Option<String>,
    warnings: Option<Vec<String>>,
}

impl UsSalesTaxGetDeclarationsResponseBuilder {
    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn jurisdictions(
        mut self,
        value: Vec<UsSalesTaxGetDeclarationsResponseJurisdictionsItem>,
    ) -> Self {
        self.jurisdictions = Some(value);
        self
    }

    pub fn sales_tax(mut self, value: impl Into<String>) -> Self {
        self.sales_tax = Some(value.into());
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsSalesTaxGetDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from`](UsSalesTaxGetDeclarationsResponseBuilder::from)
    /// - [`to`](UsSalesTaxGetDeclarationsResponseBuilder::to)
    /// - [`jurisdictions`](UsSalesTaxGetDeclarationsResponseBuilder::jurisdictions)
    /// - [`sales_tax`](UsSalesTaxGetDeclarationsResponseBuilder::sales_tax)
    /// - [`warnings`](UsSalesTaxGetDeclarationsResponseBuilder::warnings)
    pub fn build(self) -> Result<UsSalesTaxGetDeclarationsResponse, BuildError> {
        Ok(UsSalesTaxGetDeclarationsResponse {
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            jurisdictions: self
                .jurisdictions
                .ok_or_else(|| BuildError::missing_field("jurisdictions"))?,
            sales_tax: self
                .sales_tax
                .ok_or_else(|| BuildError::missing_field("sales_tax"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
