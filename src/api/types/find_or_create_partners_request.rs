pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FindOrCreatePartnersRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<FindOrCreatePartnersRequestType>,
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(rename = "vatCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_code: Option<String>,
    #[serde(rename = "peppolId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peppol_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(rename = "selfEmploymentCertNo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_employment_cert_no: Option<String>,
    #[serde(rename = "birthDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<NaiveDate>,
    /// Whether the partner acts as a business for VAT; when not set, a partner with a VAT code is a business. Regulation (EU) 282/2011 art. 18 lets a customer without a VAT number be treated as a business on other proof
    #[serde(rename = "isBusiness")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_business: Option<bool>,
    #[serde(rename = "isCustomer")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_customer: Option<bool>,
    #[serde(rename = "isSupplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_supplier: Option<bool>,
    #[serde(rename = "paymentTermDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_term_days: Option<i64>,
    /// Currency a new invoice for this partner starts with when the invoice names none
    #[serde(rename = "invoiceCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_currency: Option<FindOrCreatePartnersRequestInvoiceCurrency>,
    /// Language a new invoice for this partner starts with when the invoice names none
    #[serde(rename = "invoiceLocale")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_locale: Option<FindOrCreatePartnersRequestInvoiceLocale>,
    #[serde(rename = "creditLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_limit: Option<String>,
    #[serde(rename = "priceListId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_list_id: Option<String>,
    #[serde(rename = "groupId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    #[serde(rename = "statusId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<FindOrCreatePartnersRequestAddress>,
    #[serde(rename = "correspondenceAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correspondence_address: Option<FindOrCreatePartnersRequestCorrespondenceAddress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(rename = "documentRef")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_ref: Option<String>,
    #[serde(rename = "shortName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fax: Option<String>,
    #[serde(rename = "eoriCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eori_code: Option<String>,
    #[serde(rename = "autoDebtReminder")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_debt_reminder: Option<bool>,
    #[serde(rename = "lateInterestPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub late_interest_percent: Option<String>,
    #[serde(rename = "firstCallDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_call_date: Option<NaiveDate>,
    #[serde(rename = "lastCallDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_call_date: Option<NaiveDate>,
    #[serde(rename = "nextCallDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_call_date: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating: Option<i64>,
    #[serde(rename = "isEmployee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_employee: Option<bool>,
    #[serde(rename = "isGroupMember")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_group_member: Option<bool>,
    #[serde(rename = "isActive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    #[serde(rename = "legalCountryClass")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_country_class: Option<FindOrCreatePartnersRequestLegalCountryClass>,
    /// Tax data of the partner by key, checked against the company's country: `tin` (US, Taxpayer identification number (TIN) from Form W-9, 9 digits); `tinType` (US, Type of the taxpayer identification number, SSN, EIN, ITIN or ATIN); `taxClassification` (US, Federal tax classification (Form W-9, line 3a), individual, c-corporation, s-corporation, partnership, trust-estate, llc-c, llc-s, llc-p, other); `nonemployeeCompensation` (US, Paid for services as nonemployee compensation (Form 1099-NEC, box 1), yes or no)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifiers: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iban: Option<String>,
}

impl FindOrCreatePartnersRequest {
    pub fn builder() -> FindOrCreatePartnersRequestBuilder {
        <FindOrCreatePartnersRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FindOrCreatePartnersRequestBuilder {
    r#type: Option<FindOrCreatePartnersRequestType>,
    name: Option<String>,
    code: Option<String>,
    vat_code: Option<String>,
    peppol_id: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    self_employment_cert_no: Option<String>,
    birth_date: Option<NaiveDate>,
    is_business: Option<bool>,
    is_customer: Option<bool>,
    is_supplier: Option<bool>,
    payment_term_days: Option<i64>,
    invoice_currency: Option<FindOrCreatePartnersRequestInvoiceCurrency>,
    invoice_locale: Option<FindOrCreatePartnersRequestInvoiceLocale>,
    credit_limit: Option<String>,
    price_list_id: Option<String>,
    group_id: Option<String>,
    status_id: Option<String>,
    address: Option<FindOrCreatePartnersRequestAddress>,
    correspondence_address: Option<FindOrCreatePartnersRequestCorrespondenceAddress>,
    notes: Option<String>,
    document_ref: Option<String>,
    short_name: Option<String>,
    website: Option<String>,
    fax: Option<String>,
    eori_code: Option<String>,
    auto_debt_reminder: Option<bool>,
    late_interest_percent: Option<String>,
    first_call_date: Option<NaiveDate>,
    last_call_date: Option<NaiveDate>,
    next_call_date: Option<NaiveDate>,
    rating: Option<i64>,
    is_employee: Option<bool>,
    is_group_member: Option<bool>,
    is_active: Option<bool>,
    legal_country_class: Option<FindOrCreatePartnersRequestLegalCountryClass>,
    identifiers: Option<HashMap<String, String>>,
    iban: Option<String>,
}

impl FindOrCreatePartnersRequestBuilder {
    pub fn r#type(mut self, value: FindOrCreatePartnersRequestType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn vat_code(mut self, value: impl Into<String>) -> Self {
        self.vat_code = Some(value.into());
        self
    }

    pub fn peppol_id(mut self, value: impl Into<String>) -> Self {
        self.peppol_id = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn self_employment_cert_no(mut self, value: impl Into<String>) -> Self {
        self.self_employment_cert_no = Some(value.into());
        self
    }

    pub fn birth_date(mut self, value: NaiveDate) -> Self {
        self.birth_date = Some(value);
        self
    }

    pub fn is_business(mut self, value: bool) -> Self {
        self.is_business = Some(value);
        self
    }

    pub fn is_customer(mut self, value: bool) -> Self {
        self.is_customer = Some(value);
        self
    }

    pub fn is_supplier(mut self, value: bool) -> Self {
        self.is_supplier = Some(value);
        self
    }

    pub fn payment_term_days(mut self, value: i64) -> Self {
        self.payment_term_days = Some(value);
        self
    }

    pub fn invoice_currency(mut self, value: FindOrCreatePartnersRequestInvoiceCurrency) -> Self {
        self.invoice_currency = Some(value);
        self
    }

    pub fn invoice_locale(mut self, value: FindOrCreatePartnersRequestInvoiceLocale) -> Self {
        self.invoice_locale = Some(value);
        self
    }

    pub fn credit_limit(mut self, value: impl Into<String>) -> Self {
        self.credit_limit = Some(value.into());
        self
    }

    pub fn price_list_id(mut self, value: impl Into<String>) -> Self {
        self.price_list_id = Some(value.into());
        self
    }

    pub fn group_id(mut self, value: impl Into<String>) -> Self {
        self.group_id = Some(value.into());
        self
    }

    pub fn status_id(mut self, value: impl Into<String>) -> Self {
        self.status_id = Some(value.into());
        self
    }

    pub fn address(mut self, value: FindOrCreatePartnersRequestAddress) -> Self {
        self.address = Some(value);
        self
    }

    pub fn correspondence_address(
        mut self,
        value: FindOrCreatePartnersRequestCorrespondenceAddress,
    ) -> Self {
        self.correspondence_address = Some(value);
        self
    }

    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }

    pub fn document_ref(mut self, value: impl Into<String>) -> Self {
        self.document_ref = Some(value.into());
        self
    }

    pub fn short_name(mut self, value: impl Into<String>) -> Self {
        self.short_name = Some(value.into());
        self
    }

    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    pub fn fax(mut self, value: impl Into<String>) -> Self {
        self.fax = Some(value.into());
        self
    }

    pub fn eori_code(mut self, value: impl Into<String>) -> Self {
        self.eori_code = Some(value.into());
        self
    }

    pub fn auto_debt_reminder(mut self, value: bool) -> Self {
        self.auto_debt_reminder = Some(value);
        self
    }

    pub fn late_interest_percent(mut self, value: impl Into<String>) -> Self {
        self.late_interest_percent = Some(value.into());
        self
    }

    pub fn first_call_date(mut self, value: NaiveDate) -> Self {
        self.first_call_date = Some(value);
        self
    }

    pub fn last_call_date(mut self, value: NaiveDate) -> Self {
        self.last_call_date = Some(value);
        self
    }

    pub fn next_call_date(mut self, value: NaiveDate) -> Self {
        self.next_call_date = Some(value);
        self
    }

    pub fn rating(mut self, value: i64) -> Self {
        self.rating = Some(value);
        self
    }

    pub fn is_employee(mut self, value: bool) -> Self {
        self.is_employee = Some(value);
        self
    }

    pub fn is_group_member(mut self, value: bool) -> Self {
        self.is_group_member = Some(value);
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    pub fn legal_country_class(
        mut self,
        value: FindOrCreatePartnersRequestLegalCountryClass,
    ) -> Self {
        self.legal_country_class = Some(value);
        self
    }

    pub fn identifiers(mut self, value: HashMap<String, String>) -> Self {
        self.identifiers = Some(value);
        self
    }

    pub fn iban(mut self, value: impl Into<String>) -> Self {
        self.iban = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FindOrCreatePartnersRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](FindOrCreatePartnersRequestBuilder::name)
    pub fn build(self) -> Result<FindOrCreatePartnersRequest, BuildError> {
        Ok(FindOrCreatePartnersRequest {
            r#type: self.r#type,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            code: self.code,
            vat_code: self.vat_code,
            peppol_id: self.peppol_id,
            email: self.email,
            phone: self.phone,
            self_employment_cert_no: self.self_employment_cert_no,
            birth_date: self.birth_date,
            is_business: self.is_business,
            is_customer: self.is_customer,
            is_supplier: self.is_supplier,
            payment_term_days: self.payment_term_days,
            invoice_currency: self.invoice_currency,
            invoice_locale: self.invoice_locale,
            credit_limit: self.credit_limit,
            price_list_id: self.price_list_id,
            group_id: self.group_id,
            status_id: self.status_id,
            address: self.address,
            correspondence_address: self.correspondence_address,
            notes: self.notes,
            document_ref: self.document_ref,
            short_name: self.short_name,
            website: self.website,
            fax: self.fax,
            eori_code: self.eori_code,
            auto_debt_reminder: self.auto_debt_reminder,
            late_interest_percent: self.late_interest_percent,
            first_call_date: self.first_call_date,
            last_call_date: self.last_call_date,
            next_call_date: self.next_call_date,
            rating: self.rating,
            is_employee: self.is_employee,
            is_group_member: self.is_group_member,
            is_active: self.is_active,
            legal_country_class: self.legal_country_class,
            identifiers: self.identifiers,
            iban: self.iban,
        })
    }
}
