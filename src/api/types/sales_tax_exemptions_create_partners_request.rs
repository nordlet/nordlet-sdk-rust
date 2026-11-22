pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SalesTaxExemptionsCreatePartnersRequest {
    #[serde(rename = "partnerId")]
    #[serde(default)]
    pub partner_id: String,
    pub state: SalesTaxExemptionsCreatePartnersRequestState,
    #[serde(default)]
    pub reasons: Vec<SalesTaxExemptionsCreatePartnersRequestReasonsItem>,
    #[serde(rename = "otherReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_reason: Option<String>,
    #[serde(rename = "reasonDetail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_detail: Option<String>,
    #[serde(rename = "businessType")]
    pub business_type: SalesTaxExemptionsCreatePartnersRequestBusinessType,
    #[serde(rename = "otherBusinessType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_business_type: Option<String>,
    #[serde(rename = "idNumber")]
    #[serde(default)]
    pub id_number: String,
    #[serde(rename = "idIssuedBy")]
    #[serde(default)]
    pub id_issued_by: String,
    #[serde(rename = "singlePurchaseReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub single_purchase_reference: Option<String>,
    #[serde(rename = "signedBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed_by: Option<String>,
    #[serde(rename = "signerTitle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer_title: Option<String>,
    #[serde(rename = "signedOn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed_on: Option<NaiveDate>,
    #[serde(rename = "receivedOn")]
    #[serde(default)]
    pub received_on: NaiveDate,
}

impl SalesTaxExemptionsCreatePartnersRequest {
    pub fn builder() -> SalesTaxExemptionsCreatePartnersRequestBuilder {
        <SalesTaxExemptionsCreatePartnersRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SalesTaxExemptionsCreatePartnersRequestBuilder {
    partner_id: Option<String>,
    state: Option<SalesTaxExemptionsCreatePartnersRequestState>,
    reasons: Option<Vec<SalesTaxExemptionsCreatePartnersRequestReasonsItem>>,
    other_reason: Option<String>,
    reason_detail: Option<String>,
    business_type: Option<SalesTaxExemptionsCreatePartnersRequestBusinessType>,
    other_business_type: Option<String>,
    id_number: Option<String>,
    id_issued_by: Option<String>,
    single_purchase_reference: Option<String>,
    signed_by: Option<String>,
    signer_title: Option<String>,
    signed_on: Option<NaiveDate>,
    received_on: Option<NaiveDate>,
}

impl SalesTaxExemptionsCreatePartnersRequestBuilder {
    pub fn partner_id(mut self, value: impl Into<String>) -> Self {
        self.partner_id = Some(value.into());
        self
    }

    pub fn state(mut self, value: SalesTaxExemptionsCreatePartnersRequestState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn reasons(
        mut self,
        value: Vec<SalesTaxExemptionsCreatePartnersRequestReasonsItem>,
    ) -> Self {
        self.reasons = Some(value);
        self
    }

    pub fn other_reason(mut self, value: impl Into<String>) -> Self {
        self.other_reason = Some(value.into());
        self
    }

    pub fn reason_detail(mut self, value: impl Into<String>) -> Self {
        self.reason_detail = Some(value.into());
        self
    }

    pub fn business_type(
        mut self,
        value: SalesTaxExemptionsCreatePartnersRequestBusinessType,
    ) -> Self {
        self.business_type = Some(value);
        self
    }

    pub fn other_business_type(mut self, value: impl Into<String>) -> Self {
        self.other_business_type = Some(value.into());
        self
    }

    pub fn id_number(mut self, value: impl Into<String>) -> Self {
        self.id_number = Some(value.into());
        self
    }

    pub fn id_issued_by(mut self, value: impl Into<String>) -> Self {
        self.id_issued_by = Some(value.into());
        self
    }

    pub fn single_purchase_reference(mut self, value: impl Into<String>) -> Self {
        self.single_purchase_reference = Some(value.into());
        self
    }

    pub fn signed_by(mut self, value: impl Into<String>) -> Self {
        self.signed_by = Some(value.into());
        self
    }

    pub fn signer_title(mut self, value: impl Into<String>) -> Self {
        self.signer_title = Some(value.into());
        self
    }

    pub fn signed_on(mut self, value: NaiveDate) -> Self {
        self.signed_on = Some(value);
        self
    }

    pub fn received_on(mut self, value: NaiveDate) -> Self {
        self.received_on = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SalesTaxExemptionsCreatePartnersRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`partner_id`](SalesTaxExemptionsCreatePartnersRequestBuilder::partner_id)
    /// - [`state`](SalesTaxExemptionsCreatePartnersRequestBuilder::state)
    /// - [`reasons`](SalesTaxExemptionsCreatePartnersRequestBuilder::reasons)
    /// - [`business_type`](SalesTaxExemptionsCreatePartnersRequestBuilder::business_type)
    /// - [`id_number`](SalesTaxExemptionsCreatePartnersRequestBuilder::id_number)
    /// - [`id_issued_by`](SalesTaxExemptionsCreatePartnersRequestBuilder::id_issued_by)
    /// - [`received_on`](SalesTaxExemptionsCreatePartnersRequestBuilder::received_on)
    pub fn build(self) -> Result<SalesTaxExemptionsCreatePartnersRequest, BuildError> {
        Ok(SalesTaxExemptionsCreatePartnersRequest {
            partner_id: self
                .partner_id
                .ok_or_else(|| BuildError::missing_field("partner_id"))?,
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
            reasons: self
                .reasons
                .ok_or_else(|| BuildError::missing_field("reasons"))?,
            other_reason: self.other_reason,
            reason_detail: self.reason_detail,
            business_type: self
                .business_type
                .ok_or_else(|| BuildError::missing_field("business_type"))?,
            other_business_type: self.other_business_type,
            id_number: self
                .id_number
                .ok_or_else(|| BuildError::missing_field("id_number"))?,
            id_issued_by: self
                .id_issued_by
                .ok_or_else(|| BuildError::missing_field("id_issued_by"))?,
            single_purchase_reference: self.single_purchase_reference,
            signed_by: self.signed_by,
            signer_title: self.signer_title,
            signed_on: self.signed_on,
            received_on: self
                .received_on
                .ok_or_else(|| BuildError::missing_field("received_on"))?,
        })
    }
}
