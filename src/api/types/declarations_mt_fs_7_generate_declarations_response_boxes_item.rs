pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MtFs7GenerateDeclarationsResponseBoxesItem {
    #[serde(default)]
    pub r#box: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub value: String,
}

impl MtFs7GenerateDeclarationsResponseBoxesItem {
    pub fn builder() -> MtFs7GenerateDeclarationsResponseBoxesItemBuilder {
        <MtFs7GenerateDeclarationsResponseBoxesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MtFs7GenerateDeclarationsResponseBoxesItemBuilder {
    r#box: Option<String>,
    description: Option<String>,
    value: Option<String>,
}

impl MtFs7GenerateDeclarationsResponseBoxesItemBuilder {
    pub fn r#box(mut self, value: impl Into<String>) -> Self {
        self.r#box = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MtFs7GenerateDeclarationsResponseBoxesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#box`](MtFs7GenerateDeclarationsResponseBoxesItemBuilder::r#box)
    /// - [`description`](MtFs7GenerateDeclarationsResponseBoxesItemBuilder::description)
    /// - [`value`](MtFs7GenerateDeclarationsResponseBoxesItemBuilder::value)
    pub fn build(self) -> Result<MtFs7GenerateDeclarationsResponseBoxesItem, BuildError> {
        Ok(MtFs7GenerateDeclarationsResponseBoxesItem {
            r#box: self
                .r#box
                .ok_or_else(|| BuildError::missing_field("r#box"))?,
            description: self
                .description
                .ok_or_else(|| BuildError::missing_field("description"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
