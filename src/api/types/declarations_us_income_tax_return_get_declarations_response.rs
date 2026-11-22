pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UsIncomeTaxReturnGetDeclarationsResponse {
    pub form: UsIncomeTaxReturnGetDeclarationsResponseForm,
    #[serde(default)]
    pub scheme: String,
    #[serde(rename = "fromDate")]
    #[serde(default)]
    pub from_date: NaiveDate,
    #[serde(rename = "toDate")]
    #[serde(default)]
    pub to_date: NaiveDate,
    #[serde(default)]
    pub page1: Vec<UsIncomeTaxReturnGetDeclarationsResponsePage1Item>,
    #[serde(rename = "scheduleL")]
    #[serde(default)]
    pub schedule_l: Vec<UsIncomeTaxReturnGetDeclarationsResponseScheduleLItem>,
    #[serde(rename = "otherLines")]
    #[serde(default)]
    pub other_lines: Vec<UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItem>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl UsIncomeTaxReturnGetDeclarationsResponse {
    pub fn builder() -> UsIncomeTaxReturnGetDeclarationsResponseBuilder {
        <UsIncomeTaxReturnGetDeclarationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsIncomeTaxReturnGetDeclarationsResponseBuilder {
    form: Option<UsIncomeTaxReturnGetDeclarationsResponseForm>,
    scheme: Option<String>,
    from_date: Option<NaiveDate>,
    to_date: Option<NaiveDate>,
    page1: Option<Vec<UsIncomeTaxReturnGetDeclarationsResponsePage1Item>>,
    schedule_l: Option<Vec<UsIncomeTaxReturnGetDeclarationsResponseScheduleLItem>>,
    other_lines: Option<Vec<UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItem>>,
    warnings: Option<Vec<String>>,
}

impl UsIncomeTaxReturnGetDeclarationsResponseBuilder {
    pub fn form(mut self, value: UsIncomeTaxReturnGetDeclarationsResponseForm) -> Self {
        self.form = Some(value);
        self
    }

    pub fn scheme(mut self, value: impl Into<String>) -> Self {
        self.scheme = Some(value.into());
        self
    }

    pub fn from_date(mut self, value: NaiveDate) -> Self {
        self.from_date = Some(value);
        self
    }

    pub fn to_date(mut self, value: NaiveDate) -> Self {
        self.to_date = Some(value);
        self
    }

    pub fn page1(mut self, value: Vec<UsIncomeTaxReturnGetDeclarationsResponsePage1Item>) -> Self {
        self.page1 = Some(value);
        self
    }

    pub fn schedule_l(
        mut self,
        value: Vec<UsIncomeTaxReturnGetDeclarationsResponseScheduleLItem>,
    ) -> Self {
        self.schedule_l = Some(value);
        self
    }

    pub fn other_lines(
        mut self,
        value: Vec<UsIncomeTaxReturnGetDeclarationsResponseOtherLinesItem>,
    ) -> Self {
        self.other_lines = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsIncomeTaxReturnGetDeclarationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`form`](UsIncomeTaxReturnGetDeclarationsResponseBuilder::form)
    /// - [`scheme`](UsIncomeTaxReturnGetDeclarationsResponseBuilder::scheme)
    /// - [`from_date`](UsIncomeTaxReturnGetDeclarationsResponseBuilder::from_date)
    /// - [`to_date`](UsIncomeTaxReturnGetDeclarationsResponseBuilder::to_date)
    /// - [`page1`](UsIncomeTaxReturnGetDeclarationsResponseBuilder::page1)
    /// - [`schedule_l`](UsIncomeTaxReturnGetDeclarationsResponseBuilder::schedule_l)
    /// - [`other_lines`](UsIncomeTaxReturnGetDeclarationsResponseBuilder::other_lines)
    /// - [`warnings`](UsIncomeTaxReturnGetDeclarationsResponseBuilder::warnings)
    pub fn build(self) -> Result<UsIncomeTaxReturnGetDeclarationsResponse, BuildError> {
        Ok(UsIncomeTaxReturnGetDeclarationsResponse {
            form: self.form.ok_or_else(|| BuildError::missing_field("form"))?,
            scheme: self
                .scheme
                .ok_or_else(|| BuildError::missing_field("scheme"))?,
            from_date: self
                .from_date
                .ok_or_else(|| BuildError::missing_field("from_date"))?,
            to_date: self
                .to_date
                .ok_or_else(|| BuildError::missing_field("to_date"))?,
            page1: self
                .page1
                .ok_or_else(|| BuildError::missing_field("page1"))?,
            schedule_l: self
                .schedule_l
                .ok_or_else(|| BuildError::missing_field("schedule_l"))?,
            other_lines: self
                .other_lines
                .ok_or_else(|| BuildError::missing_field("other_lines"))?,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
