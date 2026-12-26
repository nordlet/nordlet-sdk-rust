pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CompaniesCreateAccountRequest {
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(rename = "vatCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_code: Option<String>,
    #[serde(rename = "smeExemptionNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sme_exemption_number: Option<String>,
    /// Registration numbers of the company other than `code` and `vatCode`, by key: `utr` (GB, Corporation Tax Unique Taxpayer Reference (UTR), 10 digits); `taxOfficeNumber` (GB, PAYE tax office number, 3 digits); `taxOfficeReference` (GB, PAYE tax office reference, 1 to 10 letters, digits or punctuation, not starting with a space); `accountsOfficeReference` (GB, Accounts Office reference, 13 characters: 3 digits, P, a letter, 7 digits and a digit or X); `ein` (US, Employer Identification Number (EIN), 9 digits whose first two are a prefix the IRS assigns); `deBusinessLicense` (US, Delaware business license number); `deWithholdingAccount` (US, Delaware withholding account number, 9 digits, the federal EIN); `deUnemploymentAccount` (US, Delaware unemployment insurance account number); `deUnemploymentRate` (US, Delaware unemployment insurance tax rate (%), a percentage from 0 to 100 with at most 4 decimals); `deEntityFileNumber` (US, Delaware Division of Corporations file number (formed in Delaware)); `deForeignEntityFileNumber` (US, Delaware Division of Corporations file number (formed in another state))
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifiers: Option<HashMap<String, String>>,
    #[serde(rename = "isVatPayer")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_vat_payer: Option<bool>,
    #[serde(rename = "vatPeriod")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_period: Option<CompaniesCreateAccountRequestVatPeriod>,
    /// A month in which a VAT period ends, for VAT periods that do not follow the calendar quarters
    #[serde(rename = "vatPeriodEndMonth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_period_end_month: Option<i64>,
    #[serde(rename = "fiscalYearEndMonth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_year_end_month: Option<i64>,
    /// Day of `fiscalYearEndMonth` the fiscal year ends on; the last day of the month when omitted
    #[serde(rename = "fiscalYearEndDay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_year_end_day: Option<i64>,
    /// For a 52-53-week fiscal year: the weekday it always ends on, 0 Sunday to 6 Saturday
    #[serde(rename = "fiscalYearWeekday")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_year_weekday: Option<i64>,
    /// With `fiscalYearWeekday`: `last` ends the year on the last such weekday of `fiscalYearEndMonth`, `nearest` on the one nearest the last day of that month
    #[serde(rename = "fiscalYearWeekRule")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_year_week_rule: Option<CompaniesCreateAccountRequestFiscalYearWeekRule>,
    #[serde(rename = "timeZone")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(rename = "filingOptions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filing_options: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<CompaniesCreateAccountRequestAddress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iban: Option<String>,
    #[serde(rename = "bankName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_name: Option<String>,
    #[serde(rename = "bankBic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_bic: Option<String>,
    /// Sort code, routing number, BSB, IFSC or institution number
    #[serde(rename = "bankCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_code: Option<String>,
    /// Transit number (Canada)
    #[serde(rename = "bankBranchCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_branch_code: Option<String>,
    #[serde(rename = "bankAccountNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_number: Option<String>,
    /// Prefix of the numbers of invoices issued without a document series; SF when not set
    #[serde(rename = "invoicePrefix")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_prefix: Option<String>,
    /// Language a new invoice starts with when neither the invoice nor its partner names one
    #[serde(rename = "defaultInvoiceLocale")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_invoice_locale: Option<CompaniesCreateAccountRequestDefaultInvoiceLocale>,
    /// Note a new invoice, proforma or advance invoice starts with when it names no notes
    #[serde(rename = "defaultInvoiceNote")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_invoice_note: Option<String>,
    #[serde(rename = "peppolId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peppol_id: Option<String>,
    #[serde(rename = "sepaCreditorId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sepa_creditor_id: Option<String>,
    #[serde(rename = "defaultInvoiceCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_invoice_currency: Option<String>,
    #[serde(rename = "legalForm")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_form: Option<String>,
    #[serde(rename = "registryName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registry_name: Option<String>,
    #[serde(rename = "incorporatedOn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub incorporated_on: Option<NaiveDate>,
    #[serde(rename = "shareCapital")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_capital: Option<String>,
    #[serde(rename = "accountsKeptBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts_kept_by: Option<CompaniesCreateAccountRequestAccountsKeptBy>,
    #[serde(rename = "bookkeeperName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookkeeper_name: Option<String>,
    #[serde(rename = "auditorName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auditor_name: Option<String>,
    #[serde(rename = "auditorRegistrationNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auditor_registration_number: Option<String>,
    #[serde(rename = "auditRequired")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audit_required: Option<bool>,
    /// Jurisdiction the company is registered in (immutable after creation)
    #[serde(rename = "countryCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<CompaniesCreateAccountRequestCountryCode>,
    /// Currency the ledger is kept in; defaults to the national currency of countryCode (immutable after creation)
    #[serde(rename = "baseCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_currency: Option<String>,
    /// Sandbox companies hold test data and are purged immediately on delete; `companies/convert-to-live` turns one into a live company
    #[serde(rename = "isSandbox")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_sandbox: Option<bool>,
    /// When `isSandbox` is true, preload one sample customer, one consulting service item and one draft invoice so the sandbox is ready to explore immediately
    #[serde(rename = "seedSampleData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed_sample_data: Option<bool>,
    /// The company determines its profit on a cash basis (receipts and payments, in Germany the Einnahmenüberschussrechnung of § 4 Abs. 3 EStG); it gets the cash-basis returns in its filing calendar (immutable after creation)
    #[serde(rename = "cashBasis")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash_basis: Option<bool>,
}

impl CompaniesCreateAccountRequest {
    pub fn builder() -> CompaniesCreateAccountRequestBuilder {
        <CompaniesCreateAccountRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CompaniesCreateAccountRequestBuilder {
    name: Option<String>,
    code: Option<String>,
    vat_code: Option<String>,
    sme_exemption_number: Option<String>,
    identifiers: Option<HashMap<String, String>>,
    is_vat_payer: Option<bool>,
    vat_period: Option<CompaniesCreateAccountRequestVatPeriod>,
    vat_period_end_month: Option<i64>,
    fiscal_year_end_month: Option<i64>,
    fiscal_year_end_day: Option<i64>,
    fiscal_year_weekday: Option<i64>,
    fiscal_year_week_rule: Option<CompaniesCreateAccountRequestFiscalYearWeekRule>,
    time_zone: Option<String>,
    filing_options: Option<HashMap<String, String>>,
    address: Option<CompaniesCreateAccountRequestAddress>,
    email: Option<String>,
    phone: Option<String>,
    iban: Option<String>,
    bank_name: Option<String>,
    bank_bic: Option<String>,
    bank_code: Option<String>,
    bank_branch_code: Option<String>,
    bank_account_number: Option<String>,
    invoice_prefix: Option<String>,
    default_invoice_locale: Option<CompaniesCreateAccountRequestDefaultInvoiceLocale>,
    default_invoice_note: Option<String>,
    peppol_id: Option<String>,
    sepa_creditor_id: Option<String>,
    default_invoice_currency: Option<String>,
    legal_form: Option<String>,
    registry_name: Option<String>,
    incorporated_on: Option<NaiveDate>,
    share_capital: Option<String>,
    accounts_kept_by: Option<CompaniesCreateAccountRequestAccountsKeptBy>,
    bookkeeper_name: Option<String>,
    auditor_name: Option<String>,
    auditor_registration_number: Option<String>,
    audit_required: Option<bool>,
    country_code: Option<CompaniesCreateAccountRequestCountryCode>,
    base_currency: Option<String>,
    is_sandbox: Option<bool>,
    seed_sample_data: Option<bool>,
    cash_basis: Option<bool>,
}

impl CompaniesCreateAccountRequestBuilder {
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

    pub fn sme_exemption_number(mut self, value: impl Into<String>) -> Self {
        self.sme_exemption_number = Some(value.into());
        self
    }

    pub fn identifiers(mut self, value: HashMap<String, String>) -> Self {
        self.identifiers = Some(value);
        self
    }

    pub fn is_vat_payer(mut self, value: bool) -> Self {
        self.is_vat_payer = Some(value);
        self
    }

    pub fn vat_period(mut self, value: CompaniesCreateAccountRequestVatPeriod) -> Self {
        self.vat_period = Some(value);
        self
    }

    pub fn vat_period_end_month(mut self, value: i64) -> Self {
        self.vat_period_end_month = Some(value);
        self
    }

    pub fn fiscal_year_end_month(mut self, value: i64) -> Self {
        self.fiscal_year_end_month = Some(value);
        self
    }

    pub fn fiscal_year_end_day(mut self, value: i64) -> Self {
        self.fiscal_year_end_day = Some(value);
        self
    }

    pub fn fiscal_year_weekday(mut self, value: i64) -> Self {
        self.fiscal_year_weekday = Some(value);
        self
    }

    pub fn fiscal_year_week_rule(
        mut self,
        value: CompaniesCreateAccountRequestFiscalYearWeekRule,
    ) -> Self {
        self.fiscal_year_week_rule = Some(value);
        self
    }

    pub fn time_zone(mut self, value: impl Into<String>) -> Self {
        self.time_zone = Some(value.into());
        self
    }

    pub fn filing_options(mut self, value: HashMap<String, String>) -> Self {
        self.filing_options = Some(value);
        self
    }

    pub fn address(mut self, value: CompaniesCreateAccountRequestAddress) -> Self {
        self.address = Some(value);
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

    pub fn iban(mut self, value: impl Into<String>) -> Self {
        self.iban = Some(value.into());
        self
    }

    pub fn bank_name(mut self, value: impl Into<String>) -> Self {
        self.bank_name = Some(value.into());
        self
    }

    pub fn bank_bic(mut self, value: impl Into<String>) -> Self {
        self.bank_bic = Some(value.into());
        self
    }

    pub fn bank_code(mut self, value: impl Into<String>) -> Self {
        self.bank_code = Some(value.into());
        self
    }

    pub fn bank_branch_code(mut self, value: impl Into<String>) -> Self {
        self.bank_branch_code = Some(value.into());
        self
    }

    pub fn bank_account_number(mut self, value: impl Into<String>) -> Self {
        self.bank_account_number = Some(value.into());
        self
    }

    pub fn invoice_prefix(mut self, value: impl Into<String>) -> Self {
        self.invoice_prefix = Some(value.into());
        self
    }

    pub fn default_invoice_locale(
        mut self,
        value: CompaniesCreateAccountRequestDefaultInvoiceLocale,
    ) -> Self {
        self.default_invoice_locale = Some(value);
        self
    }

    pub fn default_invoice_note(mut self, value: impl Into<String>) -> Self {
        self.default_invoice_note = Some(value.into());
        self
    }

    pub fn peppol_id(mut self, value: impl Into<String>) -> Self {
        self.peppol_id = Some(value.into());
        self
    }

    pub fn sepa_creditor_id(mut self, value: impl Into<String>) -> Self {
        self.sepa_creditor_id = Some(value.into());
        self
    }

    pub fn default_invoice_currency(mut self, value: impl Into<String>) -> Self {
        self.default_invoice_currency = Some(value.into());
        self
    }

    pub fn legal_form(mut self, value: impl Into<String>) -> Self {
        self.legal_form = Some(value.into());
        self
    }

    pub fn registry_name(mut self, value: impl Into<String>) -> Self {
        self.registry_name = Some(value.into());
        self
    }

    pub fn incorporated_on(mut self, value: NaiveDate) -> Self {
        self.incorporated_on = Some(value);
        self
    }

    pub fn share_capital(mut self, value: impl Into<String>) -> Self {
        self.share_capital = Some(value.into());
        self
    }

    pub fn accounts_kept_by(mut self, value: CompaniesCreateAccountRequestAccountsKeptBy) -> Self {
        self.accounts_kept_by = Some(value);
        self
    }

    pub fn bookkeeper_name(mut self, value: impl Into<String>) -> Self {
        self.bookkeeper_name = Some(value.into());
        self
    }

    pub fn auditor_name(mut self, value: impl Into<String>) -> Self {
        self.auditor_name = Some(value.into());
        self
    }

    pub fn auditor_registration_number(mut self, value: impl Into<String>) -> Self {
        self.auditor_registration_number = Some(value.into());
        self
    }

    pub fn audit_required(mut self, value: bool) -> Self {
        self.audit_required = Some(value);
        self
    }

    pub fn country_code(mut self, value: CompaniesCreateAccountRequestCountryCode) -> Self {
        self.country_code = Some(value);
        self
    }

    pub fn base_currency(mut self, value: impl Into<String>) -> Self {
        self.base_currency = Some(value.into());
        self
    }

    pub fn is_sandbox(mut self, value: bool) -> Self {
        self.is_sandbox = Some(value);
        self
    }

    pub fn seed_sample_data(mut self, value: bool) -> Self {
        self.seed_sample_data = Some(value);
        self
    }

    pub fn cash_basis(mut self, value: bool) -> Self {
        self.cash_basis = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CompaniesCreateAccountRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CompaniesCreateAccountRequestBuilder::name)
    pub fn build(self) -> Result<CompaniesCreateAccountRequest, BuildError> {
        Ok(CompaniesCreateAccountRequest {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            code: self.code,
            vat_code: self.vat_code,
            sme_exemption_number: self.sme_exemption_number,
            identifiers: self.identifiers,
            is_vat_payer: self.is_vat_payer,
            vat_period: self.vat_period,
            vat_period_end_month: self.vat_period_end_month,
            fiscal_year_end_month: self.fiscal_year_end_month,
            fiscal_year_end_day: self.fiscal_year_end_day,
            fiscal_year_weekday: self.fiscal_year_weekday,
            fiscal_year_week_rule: self.fiscal_year_week_rule,
            time_zone: self.time_zone,
            filing_options: self.filing_options,
            address: self.address,
            email: self.email,
            phone: self.phone,
            iban: self.iban,
            bank_name: self.bank_name,
            bank_bic: self.bank_bic,
            bank_code: self.bank_code,
            bank_branch_code: self.bank_branch_code,
            bank_account_number: self.bank_account_number,
            invoice_prefix: self.invoice_prefix,
            default_invoice_locale: self.default_invoice_locale,
            default_invoice_note: self.default_invoice_note,
            peppol_id: self.peppol_id,
            sepa_creditor_id: self.sepa_creditor_id,
            default_invoice_currency: self.default_invoice_currency,
            legal_form: self.legal_form,
            registry_name: self.registry_name,
            incorporated_on: self.incorporated_on,
            share_capital: self.share_capital,
            accounts_kept_by: self.accounts_kept_by,
            bookkeeper_name: self.bookkeeper_name,
            auditor_name: self.auditor_name,
            auditor_registration_number: self.auditor_registration_number,
            audit_required: self.audit_required,
            country_code: self.country_code,
            base_currency: self.base_currency,
            is_sandbox: self.is_sandbox,
            seed_sample_data: self.seed_sample_data,
            cash_basis: self.cash_basis,
        })
    }
}
