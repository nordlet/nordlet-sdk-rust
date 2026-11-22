pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbP45GetDeclarationsRequest {
    #[serde(rename = "employeeId")]
    #[serde(default)]
    pub employee_id: String,
}

impl GbP45GetDeclarationsRequest {
    pub fn builder() -> GbP45GetDeclarationsRequestBuilder {
        <GbP45GetDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbP45GetDeclarationsRequestBuilder {
    employee_id: Option<String>,
}

impl GbP45GetDeclarationsRequestBuilder {
    pub fn employee_id(mut self, value: impl Into<String>) -> Self {
        self.employee_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GbP45GetDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`employee_id`](GbP45GetDeclarationsRequestBuilder::employee_id)
    pub fn build(self) -> Result<GbP45GetDeclarationsRequest, BuildError> {
        Ok(GbP45GetDeclarationsRequest {
            employee_id: self
                .employee_id
                .ok_or_else(|| BuildError::missing_field("employee_id"))?,
        })
    }
}
