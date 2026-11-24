pub use crate::prelude::*;

/// What the bank gave the company for payment files from this account: the Bacs service user number for a UK account, the ACH Immediate Origin and Company Identification for a US account
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AccountsCreateBankRequestPaymentFileSettings {
    /// Bacs: the service user number (SUN) of the company for this account
    #[serde(rename = "serviceUserNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_user_number: Option<String>,
    /// Bacs: the service user's short name; defaults to the company name
    #[serde(rename = "serviceUserName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_user_name: Option<String>,
    /// Nacha: the routing number of the bank that receives the file; defaults to the account's bankCode
    #[serde(rename = "odfiRoutingNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odfi_routing_number: Option<String>,
    /// Nacha: the Immediate Origin the bank gave the company
    #[serde(rename = "immediateOrigin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub immediate_origin: Option<String>,
    /// Nacha: the name of the bank that receives the file
    #[serde(rename = "immediateDestinationName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub immediate_destination_name: Option<String>,
    /// Nacha: the Company Identification the bank gave the company
    #[serde(rename = "companyIdentification")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_identification: Option<String>,
    /// Nacha: the company name shown to the receiver; defaults to the company name
    #[serde(rename = "companyName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Nacha: the Company Discretionary Data the bank asks for
    #[serde(rename = "companyDiscretionaryData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_discretionary_data: Option<String>,
    /// pain.001: the BIC of the bank that holds this account, written as the debtor agent; required for a SEK supplier file from a Swedish account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bic: Option<String>,
    /// pain.001: the identifier the bank gave the company for file payments (at Swedbank the agreement ID), written as InitgPty/Id/OrgId/Othr with scheme BANK
    #[serde(rename = "initiatingPartyBankId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initiating_party_bank_id: Option<String>,
}

impl AccountsCreateBankRequestPaymentFileSettings {
    pub fn builder() -> AccountsCreateBankRequestPaymentFileSettingsBuilder {
        <AccountsCreateBankRequestPaymentFileSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountsCreateBankRequestPaymentFileSettingsBuilder {
    service_user_number: Option<String>,
    service_user_name: Option<String>,
    odfi_routing_number: Option<String>,
    immediate_origin: Option<String>,
    immediate_destination_name: Option<String>,
    company_identification: Option<String>,
    company_name: Option<String>,
    company_discretionary_data: Option<String>,
    bic: Option<String>,
    initiating_party_bank_id: Option<String>,
}

impl AccountsCreateBankRequestPaymentFileSettingsBuilder {
    pub fn service_user_number(mut self, value: impl Into<String>) -> Self {
        self.service_user_number = Some(value.into());
        self
    }

    pub fn service_user_name(mut self, value: impl Into<String>) -> Self {
        self.service_user_name = Some(value.into());
        self
    }

    pub fn odfi_routing_number(mut self, value: impl Into<String>) -> Self {
        self.odfi_routing_number = Some(value.into());
        self
    }

    pub fn immediate_origin(mut self, value: impl Into<String>) -> Self {
        self.immediate_origin = Some(value.into());
        self
    }

    pub fn immediate_destination_name(mut self, value: impl Into<String>) -> Self {
        self.immediate_destination_name = Some(value.into());
        self
    }

    pub fn company_identification(mut self, value: impl Into<String>) -> Self {
        self.company_identification = Some(value.into());
        self
    }

    pub fn company_name(mut self, value: impl Into<String>) -> Self {
        self.company_name = Some(value.into());
        self
    }

    pub fn company_discretionary_data(mut self, value: impl Into<String>) -> Self {
        self.company_discretionary_data = Some(value.into());
        self
    }

    pub fn bic(mut self, value: impl Into<String>) -> Self {
        self.bic = Some(value.into());
        self
    }

    pub fn initiating_party_bank_id(mut self, value: impl Into<String>) -> Self {
        self.initiating_party_bank_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AccountsCreateBankRequestPaymentFileSettings`].
    pub fn build(self) -> Result<AccountsCreateBankRequestPaymentFileSettings, BuildError> {
        Ok(AccountsCreateBankRequestPaymentFileSettings {
            service_user_number: self.service_user_number,
            service_user_name: self.service_user_name,
            odfi_routing_number: self.odfi_routing_number,
            immediate_origin: self.immediate_origin,
            immediate_destination_name: self.immediate_destination_name,
            company_identification: self.company_identification,
            company_name: self.company_name,
            company_discretionary_data: self.company_discretionary_data,
            bic: self.bic,
            initiating_party_bank_id: self.initiating_party_bank_id,
        })
    }
}
