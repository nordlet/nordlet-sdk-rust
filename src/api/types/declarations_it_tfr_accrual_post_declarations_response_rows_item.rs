pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ItTfrAccrualPostDeclarationsResponseRowsItem {
    #[serde(rename = "employeeId")]
    #[serde(default)]
    pub employee_id: String,
    #[serde(default)]
    pub name: String,
    pub destination: ItTfrAccrualPostDeclarationsResponseRowsItemDestination,
    #[serde(default)]
    pub base: String,
    #[serde(default)]
    pub quota: String,
    #[serde(rename = "contributionBase")]
    #[serde(default)]
    pub contribution_base: String,
    #[serde(default)]
    pub contribution: String,
    #[serde(default)]
    pub accrual: String,
    #[serde(rename = "leftOut")]
    #[serde(default)]
    pub left_out: Vec<ItTfrAccrualPostDeclarationsResponseRowsItemLeftOutItem>,
}

impl ItTfrAccrualPostDeclarationsResponseRowsItem {
    pub fn builder() -> ItTfrAccrualPostDeclarationsResponseRowsItemBuilder {
        <ItTfrAccrualPostDeclarationsResponseRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ItTfrAccrualPostDeclarationsResponseRowsItemBuilder {
    employee_id: Option<String>,
    name: Option<String>,
    destination: Option<ItTfrAccrualPostDeclarationsResponseRowsItemDestination>,
    base: Option<String>,
    quota: Option<String>,
    contribution_base: Option<String>,
    contribution: Option<String>,
    accrual: Option<String>,
    left_out: Option<Vec<ItTfrAccrualPostDeclarationsResponseRowsItemLeftOutItem>>,
}

impl ItTfrAccrualPostDeclarationsResponseRowsItemBuilder {
    pub fn employee_id(mut self, value: impl Into<String>) -> Self {
        self.employee_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn destination(
        mut self,
        value: ItTfrAccrualPostDeclarationsResponseRowsItemDestination,
    ) -> Self {
        self.destination = Some(value);
        self
    }

    pub fn base(mut self, value: impl Into<String>) -> Self {
        self.base = Some(value.into());
        self
    }

    pub fn quota(mut self, value: impl Into<String>) -> Self {
        self.quota = Some(value.into());
        self
    }

    pub fn contribution_base(mut self, value: impl Into<String>) -> Self {
        self.contribution_base = Some(value.into());
        self
    }

    pub fn contribution(mut self, value: impl Into<String>) -> Self {
        self.contribution = Some(value.into());
        self
    }

    pub fn accrual(mut self, value: impl Into<String>) -> Self {
        self.accrual = Some(value.into());
        self
    }

    pub fn left_out(
        mut self,
        value: Vec<ItTfrAccrualPostDeclarationsResponseRowsItemLeftOutItem>,
    ) -> Self {
        self.left_out = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ItTfrAccrualPostDeclarationsResponseRowsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`employee_id`](ItTfrAccrualPostDeclarationsResponseRowsItemBuilder::employee_id)
    /// - [`name`](ItTfrAccrualPostDeclarationsResponseRowsItemBuilder::name)
    /// - [`destination`](ItTfrAccrualPostDeclarationsResponseRowsItemBuilder::destination)
    /// - [`base`](ItTfrAccrualPostDeclarationsResponseRowsItemBuilder::base)
    /// - [`quota`](ItTfrAccrualPostDeclarationsResponseRowsItemBuilder::quota)
    /// - [`contribution_base`](ItTfrAccrualPostDeclarationsResponseRowsItemBuilder::contribution_base)
    /// - [`contribution`](ItTfrAccrualPostDeclarationsResponseRowsItemBuilder::contribution)
    /// - [`accrual`](ItTfrAccrualPostDeclarationsResponseRowsItemBuilder::accrual)
    /// - [`left_out`](ItTfrAccrualPostDeclarationsResponseRowsItemBuilder::left_out)
    pub fn build(self) -> Result<ItTfrAccrualPostDeclarationsResponseRowsItem, BuildError> {
        Ok(ItTfrAccrualPostDeclarationsResponseRowsItem {
            employee_id: self
                .employee_id
                .ok_or_else(|| BuildError::missing_field("employee_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            destination: self
                .destination
                .ok_or_else(|| BuildError::missing_field("destination"))?,
            base: self.base.ok_or_else(|| BuildError::missing_field("base"))?,
            quota: self
                .quota
                .ok_or_else(|| BuildError::missing_field("quota"))?,
            contribution_base: self
                .contribution_base
                .ok_or_else(|| BuildError::missing_field("contribution_base"))?,
            contribution: self
                .contribution
                .ok_or_else(|| BuildError::missing_field("contribution"))?,
            accrual: self
                .accrual
                .ok_or_else(|| BuildError::missing_field("accrual"))?,
            left_out: self
                .left_out
                .ok_or_else(|| BuildError::missing_field("left_out"))?,
        })
    }
}
