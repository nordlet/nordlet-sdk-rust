pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Us1099NecListDeclarationsResponseFormsItem {
    #[serde(rename = "partnerId")]
    #[serde(default)]
    pub partner_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "nameType")]
    pub name_type: Us1099NecListDeclarationsResponseFormsItemNameType,
    #[serde(rename = "tinType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tin_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tin: Option<String>,
    #[serde(rename = "taxClassification")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_classification: Option<String>,
    #[serde(default)]
    pub box1: String,
}

impl Us1099NecListDeclarationsResponseFormsItem {
    pub fn builder() -> Us1099NecListDeclarationsResponseFormsItemBuilder {
        <Us1099NecListDeclarationsResponseFormsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Us1099NecListDeclarationsResponseFormsItemBuilder {
    partner_id: Option<String>,
    name: Option<String>,
    name_type: Option<Us1099NecListDeclarationsResponseFormsItemNameType>,
    tin_type: Option<String>,
    tin: Option<String>,
    tax_classification: Option<String>,
    box1: Option<String>,
}

impl Us1099NecListDeclarationsResponseFormsItemBuilder {
    pub fn partner_id(mut self, value: impl Into<String>) -> Self {
        self.partner_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn name_type(mut self, value: Us1099NecListDeclarationsResponseFormsItemNameType) -> Self {
        self.name_type = Some(value);
        self
    }

    pub fn tin_type(mut self, value: impl Into<String>) -> Self {
        self.tin_type = Some(value.into());
        self
    }

    pub fn tin(mut self, value: impl Into<String>) -> Self {
        self.tin = Some(value.into());
        self
    }

    pub fn tax_classification(mut self, value: impl Into<String>) -> Self {
        self.tax_classification = Some(value.into());
        self
    }

    pub fn box1(mut self, value: impl Into<String>) -> Self {
        self.box1 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Us1099NecListDeclarationsResponseFormsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`partner_id`](Us1099NecListDeclarationsResponseFormsItemBuilder::partner_id)
    /// - [`name`](Us1099NecListDeclarationsResponseFormsItemBuilder::name)
    /// - [`name_type`](Us1099NecListDeclarationsResponseFormsItemBuilder::name_type)
    /// - [`box1`](Us1099NecListDeclarationsResponseFormsItemBuilder::box1)
    pub fn build(self) -> Result<Us1099NecListDeclarationsResponseFormsItem, BuildError> {
        Ok(Us1099NecListDeclarationsResponseFormsItem {
            partner_id: self
                .partner_id
                .ok_or_else(|| BuildError::missing_field("partner_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            name_type: self
                .name_type
                .ok_or_else(|| BuildError::missing_field("name_type"))?,
            tin_type: self.tin_type,
            tin: self.tin,
            tax_classification: self.tax_classification,
            box1: self.box1.ok_or_else(|| BuildError::missing_field("box1"))?,
        })
    }
}
