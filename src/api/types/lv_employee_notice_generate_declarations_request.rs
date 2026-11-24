pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LvEmployeeNoticeGenerateDeclarationsRequest {
    #[serde(rename = "contractId")]
    #[serde(default)]
    pub contract_id: String,
    pub event: LvEmployeeNoticeGenerateDeclarationsRequestEvent,
    #[serde(rename = "endCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_code: Option<LvEmployeeNoticeGenerateDeclarationsRequestEndCode>,
}

impl LvEmployeeNoticeGenerateDeclarationsRequest {
    pub fn builder() -> LvEmployeeNoticeGenerateDeclarationsRequestBuilder {
        <LvEmployeeNoticeGenerateDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LvEmployeeNoticeGenerateDeclarationsRequestBuilder {
    contract_id: Option<String>,
    event: Option<LvEmployeeNoticeGenerateDeclarationsRequestEvent>,
    end_code: Option<LvEmployeeNoticeGenerateDeclarationsRequestEndCode>,
}

impl LvEmployeeNoticeGenerateDeclarationsRequestBuilder {
    pub fn contract_id(mut self, value: impl Into<String>) -> Self {
        self.contract_id = Some(value.into());
        self
    }

    pub fn event(mut self, value: LvEmployeeNoticeGenerateDeclarationsRequestEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn end_code(mut self, value: LvEmployeeNoticeGenerateDeclarationsRequestEndCode) -> Self {
        self.end_code = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LvEmployeeNoticeGenerateDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`contract_id`](LvEmployeeNoticeGenerateDeclarationsRequestBuilder::contract_id)
    /// - [`event`](LvEmployeeNoticeGenerateDeclarationsRequestBuilder::event)
    pub fn build(self) -> Result<LvEmployeeNoticeGenerateDeclarationsRequest, BuildError> {
        Ok(LvEmployeeNoticeGenerateDeclarationsRequest {
            contract_id: self
                .contract_id
                .ok_or_else(|| BuildError::missing_field("contract_id"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            end_code: self.end_code,
        })
    }
}
