pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsDeUnemploymentGetDeclarationsResponseUc8 {
    #[serde(rename = "reportingPeriod")]
    #[serde(default)]
    pub reporting_period: String,
    #[serde(rename = "accountNo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_no: Option<String>,
    #[serde(rename = "federalIdNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub federal_id_number: Option<String>,
    #[serde(rename = "taxRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_rate: Option<String>,
    #[serde(default)]
    pub line1: Vec<f64>,
    #[serde(default)]
    pub line2: String,
    #[serde(default)]
    pub line3: String,
    #[serde(default)]
    pub line4: String,
    #[serde(default)]
    pub line5: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line6: Option<String>,
    #[serde(default)]
    pub line7: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line8: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line9: Option<String>,
    #[serde(default)]
    pub line10: String,
}

impl UsDeUnemploymentGetDeclarationsResponseUc8 {
    pub fn builder() -> UsDeUnemploymentGetDeclarationsResponseUc8Builder {
        <UsDeUnemploymentGetDeclarationsResponseUc8Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsDeUnemploymentGetDeclarationsResponseUc8Builder {
    reporting_period: Option<String>,
    account_no: Option<String>,
    federal_id_number: Option<String>,
    tax_rate: Option<String>,
    line1: Option<Vec<f64>>,
    line2: Option<String>,
    line3: Option<String>,
    line4: Option<String>,
    line5: Option<String>,
    line6: Option<String>,
    line7: Option<String>,
    line8: Option<String>,
    line9: Option<String>,
    line10: Option<String>,
}

impl UsDeUnemploymentGetDeclarationsResponseUc8Builder {
    pub fn reporting_period(mut self, value: impl Into<String>) -> Self {
        self.reporting_period = Some(value.into());
        self
    }

    pub fn account_no(mut self, value: impl Into<String>) -> Self {
        self.account_no = Some(value.into());
        self
    }

    pub fn federal_id_number(mut self, value: impl Into<String>) -> Self {
        self.federal_id_number = Some(value.into());
        self
    }

    pub fn tax_rate(mut self, value: impl Into<String>) -> Self {
        self.tax_rate = Some(value.into());
        self
    }

    pub fn line1(mut self, value: Vec<f64>) -> Self {
        self.line1 = Some(value);
        self
    }

    pub fn line2(mut self, value: impl Into<String>) -> Self {
        self.line2 = Some(value.into());
        self
    }

    pub fn line3(mut self, value: impl Into<String>) -> Self {
        self.line3 = Some(value.into());
        self
    }

    pub fn line4(mut self, value: impl Into<String>) -> Self {
        self.line4 = Some(value.into());
        self
    }

    pub fn line5(mut self, value: impl Into<String>) -> Self {
        self.line5 = Some(value.into());
        self
    }

    pub fn line6(mut self, value: impl Into<String>) -> Self {
        self.line6 = Some(value.into());
        self
    }

    pub fn line7(mut self, value: impl Into<String>) -> Self {
        self.line7 = Some(value.into());
        self
    }

    pub fn line8(mut self, value: impl Into<String>) -> Self {
        self.line8 = Some(value.into());
        self
    }

    pub fn line9(mut self, value: impl Into<String>) -> Self {
        self.line9 = Some(value.into());
        self
    }

    pub fn line10(mut self, value: impl Into<String>) -> Self {
        self.line10 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsDeUnemploymentGetDeclarationsResponseUc8`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reporting_period`](UsDeUnemploymentGetDeclarationsResponseUc8Builder::reporting_period)
    /// - [`line1`](UsDeUnemploymentGetDeclarationsResponseUc8Builder::line1)
    /// - [`line2`](UsDeUnemploymentGetDeclarationsResponseUc8Builder::line2)
    /// - [`line3`](UsDeUnemploymentGetDeclarationsResponseUc8Builder::line3)
    /// - [`line4`](UsDeUnemploymentGetDeclarationsResponseUc8Builder::line4)
    /// - [`line5`](UsDeUnemploymentGetDeclarationsResponseUc8Builder::line5)
    /// - [`line7`](UsDeUnemploymentGetDeclarationsResponseUc8Builder::line7)
    /// - [`line10`](UsDeUnemploymentGetDeclarationsResponseUc8Builder::line10)
    pub fn build(self) -> Result<UsDeUnemploymentGetDeclarationsResponseUc8, BuildError> {
        Ok(UsDeUnemploymentGetDeclarationsResponseUc8 {
            reporting_period: self
                .reporting_period
                .ok_or_else(|| BuildError::missing_field("reporting_period"))?,
            account_no: self.account_no,
            federal_id_number: self.federal_id_number,
            tax_rate: self.tax_rate,
            line1: self
                .line1
                .ok_or_else(|| BuildError::missing_field("line1"))?,
            line2: self
                .line2
                .ok_or_else(|| BuildError::missing_field("line2"))?,
            line3: self
                .line3
                .ok_or_else(|| BuildError::missing_field("line3"))?,
            line4: self
                .line4
                .ok_or_else(|| BuildError::missing_field("line4"))?,
            line5: self
                .line5
                .ok_or_else(|| BuildError::missing_field("line5"))?,
            line6: self.line6,
            line7: self
                .line7
                .ok_or_else(|| BuildError::missing_field("line7"))?,
            line8: self.line8,
            line9: self.line9,
            line10: self
                .line10
                .ok_or_else(|| BuildError::missing_field("line10"))?,
        })
    }
}
