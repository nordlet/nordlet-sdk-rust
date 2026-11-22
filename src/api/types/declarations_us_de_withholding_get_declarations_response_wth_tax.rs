pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsDeWithholdingGetDeclarationsResponseWthTax {
    #[serde(rename = "taxpayerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taxpayer_id: Option<String>,
    #[serde(rename = "taxPeriodBeginning")]
    #[serde(default)]
    pub tax_period_beginning: String,
    #[serde(rename = "taxPeriodEnding")]
    #[serde(default)]
    pub tax_period_ending: String,
    #[serde(default)]
    pub line1: String,
    #[serde(default)]
    pub line2: String,
}

impl UsDeWithholdingGetDeclarationsResponseWthTax {
    pub fn builder() -> UsDeWithholdingGetDeclarationsResponseWthTaxBuilder {
        <UsDeWithholdingGetDeclarationsResponseWthTaxBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsDeWithholdingGetDeclarationsResponseWthTaxBuilder {
    taxpayer_id: Option<String>,
    tax_period_beginning: Option<String>,
    tax_period_ending: Option<String>,
    line1: Option<String>,
    line2: Option<String>,
}

impl UsDeWithholdingGetDeclarationsResponseWthTaxBuilder {
    pub fn taxpayer_id(mut self, value: impl Into<String>) -> Self {
        self.taxpayer_id = Some(value.into());
        self
    }

    pub fn tax_period_beginning(mut self, value: impl Into<String>) -> Self {
        self.tax_period_beginning = Some(value.into());
        self
    }

    pub fn tax_period_ending(mut self, value: impl Into<String>) -> Self {
        self.tax_period_ending = Some(value.into());
        self
    }

    pub fn line1(mut self, value: impl Into<String>) -> Self {
        self.line1 = Some(value.into());
        self
    }

    pub fn line2(mut self, value: impl Into<String>) -> Self {
        self.line2 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsDeWithholdingGetDeclarationsResponseWthTax`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tax_period_beginning`](UsDeWithholdingGetDeclarationsResponseWthTaxBuilder::tax_period_beginning)
    /// - [`tax_period_ending`](UsDeWithholdingGetDeclarationsResponseWthTaxBuilder::tax_period_ending)
    /// - [`line1`](UsDeWithholdingGetDeclarationsResponseWthTaxBuilder::line1)
    /// - [`line2`](UsDeWithholdingGetDeclarationsResponseWthTaxBuilder::line2)
    pub fn build(self) -> Result<UsDeWithholdingGetDeclarationsResponseWthTax, BuildError> {
        Ok(UsDeWithholdingGetDeclarationsResponseWthTax {
            taxpayer_id: self.taxpayer_id,
            tax_period_beginning: self
                .tax_period_beginning
                .ok_or_else(|| BuildError::missing_field("tax_period_beginning"))?,
            tax_period_ending: self
                .tax_period_ending
                .ok_or_else(|| BuildError::missing_field("tax_period_ending"))?,
            line1: self
                .line1
                .ok_or_else(|| BuildError::missing_field("line1"))?,
            line2: self
                .line2
                .ok_or_else(|| BuildError::missing_field("line2"))?,
        })
    }
}
