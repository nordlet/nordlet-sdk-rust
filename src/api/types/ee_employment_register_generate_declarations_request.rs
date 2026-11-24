pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EeEmploymentRegisterGenerateDeclarationsRequest {
    #[serde(rename = "contractId")]
    #[serde(default)]
    pub contract_id: String,
    pub event: EeEmploymentRegisterGenerateDeclarationsRequestEvent,
}

impl EeEmploymentRegisterGenerateDeclarationsRequest {
    pub fn builder() -> EeEmploymentRegisterGenerateDeclarationsRequestBuilder {
        <EeEmploymentRegisterGenerateDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeEmploymentRegisterGenerateDeclarationsRequestBuilder {
    contract_id: Option<String>,
    event: Option<EeEmploymentRegisterGenerateDeclarationsRequestEvent>,
}

impl EeEmploymentRegisterGenerateDeclarationsRequestBuilder {
    pub fn contract_id(mut self, value: impl Into<String>) -> Self {
        self.contract_id = Some(value.into());
        self
    }

    pub fn event(mut self, value: EeEmploymentRegisterGenerateDeclarationsRequestEvent) -> Self {
        self.event = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeEmploymentRegisterGenerateDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`contract_id`](EeEmploymentRegisterGenerateDeclarationsRequestBuilder::contract_id)
    /// - [`event`](EeEmploymentRegisterGenerateDeclarationsRequestBuilder::event)
    pub fn build(self) -> Result<EeEmploymentRegisterGenerateDeclarationsRequest, BuildError> {
        Ok(EeEmploymentRegisterGenerateDeclarationsRequest {
            contract_id: self
                .contract_id
                .ok_or_else(|| BuildError::missing_field("contract_id"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
        })
    }
}
