pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EuOssNonUnionComputeDeclarationsRequest {
    #[serde(default)]
    pub year: i64,
    #[serde(default)]
    pub quarter: i64,
    #[serde(rename = "memberStateOfIdentification")]
    pub member_state_of_identification:
        EuOssNonUnionComputeDeclarationsRequestMemberStateOfIdentification,
}

impl EuOssNonUnionComputeDeclarationsRequest {
    pub fn builder() -> EuOssNonUnionComputeDeclarationsRequestBuilder {
        <EuOssNonUnionComputeDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EuOssNonUnionComputeDeclarationsRequestBuilder {
    year: Option<i64>,
    quarter: Option<i64>,
    member_state_of_identification:
        Option<EuOssNonUnionComputeDeclarationsRequestMemberStateOfIdentification>,
}

impl EuOssNonUnionComputeDeclarationsRequestBuilder {
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }

    pub fn quarter(mut self, value: i64) -> Self {
        self.quarter = Some(value);
        self
    }

    pub fn member_state_of_identification(
        mut self,
        value: EuOssNonUnionComputeDeclarationsRequestMemberStateOfIdentification,
    ) -> Self {
        self.member_state_of_identification = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EuOssNonUnionComputeDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`year`](EuOssNonUnionComputeDeclarationsRequestBuilder::year)
    /// - [`quarter`](EuOssNonUnionComputeDeclarationsRequestBuilder::quarter)
    /// - [`member_state_of_identification`](EuOssNonUnionComputeDeclarationsRequestBuilder::member_state_of_identification)
    pub fn build(self) -> Result<EuOssNonUnionComputeDeclarationsRequest, BuildError> {
        Ok(EuOssNonUnionComputeDeclarationsRequest {
            year: self.year.ok_or_else(|| BuildError::missing_field("year"))?,
            quarter: self
                .quarter
                .ok_or_else(|| BuildError::missing_field("quarter"))?,
            member_state_of_identification: self
                .member_state_of_identification
                .ok_or_else(|| BuildError::missing_field("member_state_of_identification"))?,
        })
    }
}
