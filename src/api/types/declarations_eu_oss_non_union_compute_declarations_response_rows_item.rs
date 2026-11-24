pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EuOssNonUnionComputeDeclarationsResponseRowsItem {
    #[serde(rename = "countryCode")]
    #[serde(default)]
    pub country_code: String,
    #[serde(rename = "rateType")]
    pub rate_type: EuOssNonUnionComputeDeclarationsResponseRowsItemRateType,
    #[serde(rename = "vatRatePercent")]
    #[serde(default)]
    pub vat_rate_percent: String,
    #[serde(rename = "taxableAmount")]
    #[serde(default)]
    pub taxable_amount: String,
    #[serde(rename = "vatAmount")]
    #[serde(default)]
    pub vat_amount: String,
    #[serde(default)]
    pub documents: i64,
}

impl EuOssNonUnionComputeDeclarationsResponseRowsItem {
    pub fn builder() -> EuOssNonUnionComputeDeclarationsResponseRowsItemBuilder {
        <EuOssNonUnionComputeDeclarationsResponseRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EuOssNonUnionComputeDeclarationsResponseRowsItemBuilder {
    country_code: Option<String>,
    rate_type: Option<EuOssNonUnionComputeDeclarationsResponseRowsItemRateType>,
    vat_rate_percent: Option<String>,
    taxable_amount: Option<String>,
    vat_amount: Option<String>,
    documents: Option<i64>,
}

impl EuOssNonUnionComputeDeclarationsResponseRowsItemBuilder {
    pub fn country_code(mut self, value: impl Into<String>) -> Self {
        self.country_code = Some(value.into());
        self
    }

    pub fn rate_type(
        mut self,
        value: EuOssNonUnionComputeDeclarationsResponseRowsItemRateType,
    ) -> Self {
        self.rate_type = Some(value);
        self
    }

    pub fn vat_rate_percent(mut self, value: impl Into<String>) -> Self {
        self.vat_rate_percent = Some(value.into());
        self
    }

    pub fn taxable_amount(mut self, value: impl Into<String>) -> Self {
        self.taxable_amount = Some(value.into());
        self
    }

    pub fn vat_amount(mut self, value: impl Into<String>) -> Self {
        self.vat_amount = Some(value.into());
        self
    }

    pub fn documents(mut self, value: i64) -> Self {
        self.documents = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EuOssNonUnionComputeDeclarationsResponseRowsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`country_code`](EuOssNonUnionComputeDeclarationsResponseRowsItemBuilder::country_code)
    /// - [`rate_type`](EuOssNonUnionComputeDeclarationsResponseRowsItemBuilder::rate_type)
    /// - [`vat_rate_percent`](EuOssNonUnionComputeDeclarationsResponseRowsItemBuilder::vat_rate_percent)
    /// - [`taxable_amount`](EuOssNonUnionComputeDeclarationsResponseRowsItemBuilder::taxable_amount)
    /// - [`vat_amount`](EuOssNonUnionComputeDeclarationsResponseRowsItemBuilder::vat_amount)
    /// - [`documents`](EuOssNonUnionComputeDeclarationsResponseRowsItemBuilder::documents)
    pub fn build(self) -> Result<EuOssNonUnionComputeDeclarationsResponseRowsItem, BuildError> {
        Ok(EuOssNonUnionComputeDeclarationsResponseRowsItem {
            country_code: self
                .country_code
                .ok_or_else(|| BuildError::missing_field("country_code"))?,
            rate_type: self
                .rate_type
                .ok_or_else(|| BuildError::missing_field("rate_type"))?,
            vat_rate_percent: self
                .vat_rate_percent
                .ok_or_else(|| BuildError::missing_field("vat_rate_percent"))?,
            taxable_amount: self
                .taxable_amount
                .ok_or_else(|| BuildError::missing_field("taxable_amount"))?,
            vat_amount: self
                .vat_amount
                .ok_or_else(|| BuildError::missing_field("vat_amount"))?,
            documents: self
                .documents
                .ok_or_else(|| BuildError::missing_field("documents"))?,
        })
    }
}
