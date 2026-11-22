pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Us1099NecListDeclarationsResponseExcludedItem {
    #[serde(rename = "partnerId")]
    #[serde(default)]
    pub partner_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub paid: String,
    #[serde(default)]
    pub reason: String,
}

impl Us1099NecListDeclarationsResponseExcludedItem {
    pub fn builder() -> Us1099NecListDeclarationsResponseExcludedItemBuilder {
        <Us1099NecListDeclarationsResponseExcludedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Us1099NecListDeclarationsResponseExcludedItemBuilder {
    partner_id: Option<String>,
    name: Option<String>,
    paid: Option<String>,
    reason: Option<String>,
}

impl Us1099NecListDeclarationsResponseExcludedItemBuilder {
    pub fn partner_id(mut self, value: impl Into<String>) -> Self {
        self.partner_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn paid(mut self, value: impl Into<String>) -> Self {
        self.paid = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Us1099NecListDeclarationsResponseExcludedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`partner_id`](Us1099NecListDeclarationsResponseExcludedItemBuilder::partner_id)
    /// - [`name`](Us1099NecListDeclarationsResponseExcludedItemBuilder::name)
    /// - [`paid`](Us1099NecListDeclarationsResponseExcludedItemBuilder::paid)
    /// - [`reason`](Us1099NecListDeclarationsResponseExcludedItemBuilder::reason)
    pub fn build(self) -> Result<Us1099NecListDeclarationsResponseExcludedItem, BuildError> {
        Ok(Us1099NecListDeclarationsResponseExcludedItem {
            partner_id: self
                .partner_id
                .ok_or_else(|| BuildError::missing_field("partner_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            paid: self.paid.ok_or_else(|| BuildError::missing_field("paid"))?,
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
