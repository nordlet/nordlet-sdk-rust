pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct InvoicesCreateSalesResponse {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "partnerId")]
    #[serde(default)]
    pub partner_id: String,
    pub r#type: InvoicesCreateSalesResponseType,
    pub status: InvoicesCreateSalesResponseStatus,
    #[serde(rename = "paymentStatus")]
    pub payment_status: InvoicesCreateSalesResponsePaymentStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    #[serde(rename = "fullNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_number: Option<String>,
    #[serde(rename = "issueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue_date: Option<NaiveDate>,
    #[serde(rename = "dueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<NaiveDate>,
    #[serde(default)]
    pub currency: String,
    #[serde(rename = "fxRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fx_rate: Option<String>,
    #[serde(rename = "netTotal")]
    #[serde(default)]
    pub net_total: String,
    #[serde(rename = "vatTotal")]
    #[serde(default)]
    pub vat_total: String,
    #[serde(rename = "grossTotal")]
    #[serde(default)]
    pub gross_total: String,
    #[serde(rename = "salesTaxPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sales_tax_percent: Option<String>,
    #[serde(rename = "salesTaxTotal")]
    #[serde(default)]
    pub sales_tax_total: String,
    #[serde(rename = "salesTaxJurisdiction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sales_tax_jurisdiction: Option<String>,
    #[serde(rename = "salesTaxExemptionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sales_tax_exemption_id: Option<String>,
    #[serde(rename = "deliveryAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address: Option<InvoicesCreateSalesResponseDeliveryAddress>,
    #[serde(rename = "paidAmount")]
    #[serde(default)]
    pub paid_amount: String,
    /// True for an issued advance invoice whose VAT is due when it is paid, and for its credit notes: the VAT is posted and declared with each payment, not at issue
    #[serde(rename = "advanceVatOnPayment")]
    #[serde(default)]
    pub advance_vat_on_payment: bool,
    #[serde(rename = "journalTransactionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub journal_transaction_id: Option<String>,
    #[serde(rename = "reversedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub reversed_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "reversalJournalTransactionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reversal_journal_transaction_id: Option<String>,
    #[serde(rename = "reversalReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reversal_reason: Option<String>,
    #[serde(rename = "appliedToInvoiceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_to_invoice_id: Option<String>,
    #[serde(rename = "creditedInvoiceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credited_invoice_id: Option<String>,
    #[serde(rename = "creditedInvoiceReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credited_invoice_reference: Option<String>,
    #[serde(rename = "creditedInvoiceDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credited_invoice_date: Option<NaiveDate>,
    #[serde(rename = "agreementId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agreement_id: Option<String>,
    #[serde(rename = "vatScheme")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_scheme: Option<InvoicesCreateSalesResponseVatScheme>,
    #[serde(rename = "intrastatTransportMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intrastat_transport_mode: Option<String>,
    #[serde(rename = "intrastatDeliveryTerms")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intrastat_delivery_terms: Option<String>,
    #[serde(rename = "intrastatRegion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intrastat_region: Option<String>,
    #[serde(rename = "intrastatNatureOfTransaction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intrastat_nature_of_transaction: Option<String>,
    #[serde(rename = "vatCountryCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_country_code: Option<String>,
    #[serde(rename = "deemedSupplier")]
    #[serde(default)]
    pub deemed_supplier: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(rename = "documentRef")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_ref: Option<String>,
    #[serde(rename = "operationTypeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_type_id: Option<String>,
    #[serde(rename = "documentSeriesId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_series_id: Option<String>,
    #[serde(rename = "seriesLabel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series_label: Option<String>,
    #[serde(rename = "discountPercent")]
    #[serde(default)]
    pub discount_percent: String,
    #[serde(rename = "orderNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_number: Option<String>,
    /// The order or contract an advance invoice is paid for: each line with the name of the goods or services, its net value and VAT, and the VAT type or rate, in the currency of the advance invoice. The Polish KSeF FA(3) file of an advance invoice writes it as the Zamowienie element (VAT Act art. 106f ust. 1 pkt 4). Only on an advance invoice (422).
    #[serde(rename = "advanceOrder")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advance_order: Option<InvoicesCreateSalesResponseAdvanceOrder>,
    #[serde(rename = "issuedByName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issued_by_name: Option<String>,
    #[serde(rename = "issuedByTitle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issued_by_title: Option<String>,
    #[serde(rename = "receivedByName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_by_name: Option<String>,
    #[serde(rename = "receivedByTitle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_by_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(rename = "recurringInvoiceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurring_invoice_id: Option<String>,
    #[serde(rename = "lockedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub locked_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "lockedBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked_by: Option<String>,
    #[serde(rename = "payToken")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_token: Option<String>,
    #[serde(rename = "payLinkEnabled")]
    #[serde(default)]
    pub pay_link_enabled: bool,
    #[serde(rename = "debtRemindersEnabled")]
    #[serde(default)]
    pub debt_reminders_enabled: bool,
    #[serde(rename = "einvoiceSystem")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub einvoice_system: Option<String>,
    #[serde(rename = "einvoiceTransport")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub einvoice_transport: Option<String>,
    #[serde(rename = "einvoiceMessageId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub einvoice_message_id: Option<String>,
    #[serde(rename = "einvoiceNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub einvoice_number: Option<String>,
    #[serde(rename = "einvoiceStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub einvoice_status: Option<String>,
    #[serde(rename = "einvoiceDetail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub einvoice_detail: Option<String>,
    #[serde(rename = "einvoiceSentAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub einvoice_sent_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "einvoiceCheckedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub einvoice_checked_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "peppolMessageId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peppol_message_id: Option<String>,
    #[serde(rename = "peppolStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peppol_status: Option<String>,
    #[serde(rename = "peppolDetail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peppol_detail: Option<String>,
    #[serde(rename = "peppolSentAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub peppol_sent_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "peppolCheckedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub peppol_checked_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub updated_at: DateTime<FixedOffset>,
    /// Gross amount of an advance invoice applied to final invoices so far; null on other documents
    #[serde(rename = "advanceAppliedAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advance_applied_amount: Option<String>,
    #[serde(default)]
    pub lines: Vec<InvoicesCreateSalesResponseLinesItem>,
    #[serde(rename = "vatEvidence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_evidence: Option<InvoicesCreateSalesResponseVatEvidence>,
    #[serde(default)]
    pub warnings: Vec<InvoicesCreateSalesResponseWarningsItem>,
}

impl InvoicesCreateSalesResponse {
    pub fn builder() -> InvoicesCreateSalesResponseBuilder {
        <InvoicesCreateSalesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesCreateSalesResponseBuilder {
    id: Option<String>,
    partner_id: Option<String>,
    r#type: Option<InvoicesCreateSalesResponseType>,
    status: Option<InvoicesCreateSalesResponseStatus>,
    payment_status: Option<InvoicesCreateSalesResponsePaymentStatus>,
    series: Option<String>,
    number: Option<i64>,
    full_number: Option<String>,
    issue_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    currency: Option<String>,
    fx_rate: Option<String>,
    net_total: Option<String>,
    vat_total: Option<String>,
    gross_total: Option<String>,
    sales_tax_percent: Option<String>,
    sales_tax_total: Option<String>,
    sales_tax_jurisdiction: Option<String>,
    sales_tax_exemption_id: Option<String>,
    delivery_address: Option<InvoicesCreateSalesResponseDeliveryAddress>,
    paid_amount: Option<String>,
    advance_vat_on_payment: Option<bool>,
    journal_transaction_id: Option<String>,
    reversed_at: Option<DateTime<FixedOffset>>,
    reversal_journal_transaction_id: Option<String>,
    reversal_reason: Option<String>,
    applied_to_invoice_id: Option<String>,
    credited_invoice_id: Option<String>,
    credited_invoice_reference: Option<String>,
    credited_invoice_date: Option<NaiveDate>,
    agreement_id: Option<String>,
    vat_scheme: Option<InvoicesCreateSalesResponseVatScheme>,
    intrastat_transport_mode: Option<String>,
    intrastat_delivery_terms: Option<String>,
    intrastat_region: Option<String>,
    intrastat_nature_of_transaction: Option<String>,
    vat_country_code: Option<String>,
    deemed_supplier: Option<bool>,
    notes: Option<String>,
    document_ref: Option<String>,
    operation_type_id: Option<String>,
    document_series_id: Option<String>,
    series_label: Option<String>,
    discount_percent: Option<String>,
    order_number: Option<String>,
    advance_order: Option<InvoicesCreateSalesResponseAdvanceOrder>,
    issued_by_name: Option<String>,
    issued_by_title: Option<String>,
    received_by_name: Option<String>,
    received_by_title: Option<String>,
    locale: Option<String>,
    recurring_invoice_id: Option<String>,
    locked_at: Option<DateTime<FixedOffset>>,
    locked_by: Option<String>,
    pay_token: Option<String>,
    pay_link_enabled: Option<bool>,
    debt_reminders_enabled: Option<bool>,
    einvoice_system: Option<String>,
    einvoice_transport: Option<String>,
    einvoice_message_id: Option<String>,
    einvoice_number: Option<String>,
    einvoice_status: Option<String>,
    einvoice_detail: Option<String>,
    einvoice_sent_at: Option<DateTime<FixedOffset>>,
    einvoice_checked_at: Option<DateTime<FixedOffset>>,
    peppol_message_id: Option<String>,
    peppol_status: Option<String>,
    peppol_detail: Option<String>,
    peppol_sent_at: Option<DateTime<FixedOffset>>,
    peppol_checked_at: Option<DateTime<FixedOffset>>,
    created_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
    advance_applied_amount: Option<String>,
    lines: Option<Vec<InvoicesCreateSalesResponseLinesItem>>,
    vat_evidence: Option<InvoicesCreateSalesResponseVatEvidence>,
    warnings: Option<Vec<InvoicesCreateSalesResponseWarningsItem>>,
}

impl InvoicesCreateSalesResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn partner_id(mut self, value: impl Into<String>) -> Self {
        self.partner_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: InvoicesCreateSalesResponseType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn status(mut self, value: InvoicesCreateSalesResponseStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn payment_status(mut self, value: InvoicesCreateSalesResponsePaymentStatus) -> Self {
        self.payment_status = Some(value);
        self
    }

    pub fn series(mut self, value: impl Into<String>) -> Self {
        self.series = Some(value.into());
        self
    }

    pub fn number(mut self, value: i64) -> Self {
        self.number = Some(value);
        self
    }

    pub fn full_number(mut self, value: impl Into<String>) -> Self {
        self.full_number = Some(value.into());
        self
    }

    pub fn issue_date(mut self, value: NaiveDate) -> Self {
        self.issue_date = Some(value);
        self
    }

    pub fn due_date(mut self, value: NaiveDate) -> Self {
        self.due_date = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn fx_rate(mut self, value: impl Into<String>) -> Self {
        self.fx_rate = Some(value.into());
        self
    }

    pub fn net_total(mut self, value: impl Into<String>) -> Self {
        self.net_total = Some(value.into());
        self
    }

    pub fn vat_total(mut self, value: impl Into<String>) -> Self {
        self.vat_total = Some(value.into());
        self
    }

    pub fn gross_total(mut self, value: impl Into<String>) -> Self {
        self.gross_total = Some(value.into());
        self
    }

    pub fn sales_tax_percent(mut self, value: impl Into<String>) -> Self {
        self.sales_tax_percent = Some(value.into());
        self
    }

    pub fn sales_tax_total(mut self, value: impl Into<String>) -> Self {
        self.sales_tax_total = Some(value.into());
        self
    }

    pub fn sales_tax_jurisdiction(mut self, value: impl Into<String>) -> Self {
        self.sales_tax_jurisdiction = Some(value.into());
        self
    }

    pub fn sales_tax_exemption_id(mut self, value: impl Into<String>) -> Self {
        self.sales_tax_exemption_id = Some(value.into());
        self
    }

    pub fn delivery_address(mut self, value: InvoicesCreateSalesResponseDeliveryAddress) -> Self {
        self.delivery_address = Some(value);
        self
    }

    pub fn paid_amount(mut self, value: impl Into<String>) -> Self {
        self.paid_amount = Some(value.into());
        self
    }

    pub fn advance_vat_on_payment(mut self, value: bool) -> Self {
        self.advance_vat_on_payment = Some(value);
        self
    }

    pub fn journal_transaction_id(mut self, value: impl Into<String>) -> Self {
        self.journal_transaction_id = Some(value.into());
        self
    }

    pub fn reversed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.reversed_at = Some(value);
        self
    }

    pub fn reversal_journal_transaction_id(mut self, value: impl Into<String>) -> Self {
        self.reversal_journal_transaction_id = Some(value.into());
        self
    }

    pub fn reversal_reason(mut self, value: impl Into<String>) -> Self {
        self.reversal_reason = Some(value.into());
        self
    }

    pub fn applied_to_invoice_id(mut self, value: impl Into<String>) -> Self {
        self.applied_to_invoice_id = Some(value.into());
        self
    }

    pub fn credited_invoice_id(mut self, value: impl Into<String>) -> Self {
        self.credited_invoice_id = Some(value.into());
        self
    }

    pub fn credited_invoice_reference(mut self, value: impl Into<String>) -> Self {
        self.credited_invoice_reference = Some(value.into());
        self
    }

    pub fn credited_invoice_date(mut self, value: NaiveDate) -> Self {
        self.credited_invoice_date = Some(value);
        self
    }

    pub fn agreement_id(mut self, value: impl Into<String>) -> Self {
        self.agreement_id = Some(value.into());
        self
    }

    pub fn vat_scheme(mut self, value: InvoicesCreateSalesResponseVatScheme) -> Self {
        self.vat_scheme = Some(value);
        self
    }

    pub fn intrastat_transport_mode(mut self, value: impl Into<String>) -> Self {
        self.intrastat_transport_mode = Some(value.into());
        self
    }

    pub fn intrastat_delivery_terms(mut self, value: impl Into<String>) -> Self {
        self.intrastat_delivery_terms = Some(value.into());
        self
    }

    pub fn intrastat_region(mut self, value: impl Into<String>) -> Self {
        self.intrastat_region = Some(value.into());
        self
    }

    pub fn intrastat_nature_of_transaction(mut self, value: impl Into<String>) -> Self {
        self.intrastat_nature_of_transaction = Some(value.into());
        self
    }

    pub fn vat_country_code(mut self, value: impl Into<String>) -> Self {
        self.vat_country_code = Some(value.into());
        self
    }

    pub fn deemed_supplier(mut self, value: bool) -> Self {
        self.deemed_supplier = Some(value);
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

    pub fn operation_type_id(mut self, value: impl Into<String>) -> Self {
        self.operation_type_id = Some(value.into());
        self
    }

    pub fn document_series_id(mut self, value: impl Into<String>) -> Self {
        self.document_series_id = Some(value.into());
        self
    }

    pub fn series_label(mut self, value: impl Into<String>) -> Self {
        self.series_label = Some(value.into());
        self
    }

    pub fn discount_percent(mut self, value: impl Into<String>) -> Self {
        self.discount_percent = Some(value.into());
        self
    }

    pub fn order_number(mut self, value: impl Into<String>) -> Self {
        self.order_number = Some(value.into());
        self
    }

    pub fn advance_order(mut self, value: InvoicesCreateSalesResponseAdvanceOrder) -> Self {
        self.advance_order = Some(value);
        self
    }

    pub fn issued_by_name(mut self, value: impl Into<String>) -> Self {
        self.issued_by_name = Some(value.into());
        self
    }

    pub fn issued_by_title(mut self, value: impl Into<String>) -> Self {
        self.issued_by_title = Some(value.into());
        self
    }

    pub fn received_by_name(mut self, value: impl Into<String>) -> Self {
        self.received_by_name = Some(value.into());
        self
    }

    pub fn received_by_title(mut self, value: impl Into<String>) -> Self {
        self.received_by_title = Some(value.into());
        self
    }

    pub fn locale(mut self, value: impl Into<String>) -> Self {
        self.locale = Some(value.into());
        self
    }

    pub fn recurring_invoice_id(mut self, value: impl Into<String>) -> Self {
        self.recurring_invoice_id = Some(value.into());
        self
    }

    pub fn locked_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.locked_at = Some(value);
        self
    }

    pub fn locked_by(mut self, value: impl Into<String>) -> Self {
        self.locked_by = Some(value.into());
        self
    }

    pub fn pay_token(mut self, value: impl Into<String>) -> Self {
        self.pay_token = Some(value.into());
        self
    }

    pub fn pay_link_enabled(mut self, value: bool) -> Self {
        self.pay_link_enabled = Some(value);
        self
    }

    pub fn debt_reminders_enabled(mut self, value: bool) -> Self {
        self.debt_reminders_enabled = Some(value);
        self
    }

    pub fn einvoice_system(mut self, value: impl Into<String>) -> Self {
        self.einvoice_system = Some(value.into());
        self
    }

    pub fn einvoice_transport(mut self, value: impl Into<String>) -> Self {
        self.einvoice_transport = Some(value.into());
        self
    }

    pub fn einvoice_message_id(mut self, value: impl Into<String>) -> Self {
        self.einvoice_message_id = Some(value.into());
        self
    }

    pub fn einvoice_number(mut self, value: impl Into<String>) -> Self {
        self.einvoice_number = Some(value.into());
        self
    }

    pub fn einvoice_status(mut self, value: impl Into<String>) -> Self {
        self.einvoice_status = Some(value.into());
        self
    }

    pub fn einvoice_detail(mut self, value: impl Into<String>) -> Self {
        self.einvoice_detail = Some(value.into());
        self
    }

    pub fn einvoice_sent_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.einvoice_sent_at = Some(value);
        self
    }

    pub fn einvoice_checked_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.einvoice_checked_at = Some(value);
        self
    }

    pub fn peppol_message_id(mut self, value: impl Into<String>) -> Self {
        self.peppol_message_id = Some(value.into());
        self
    }

    pub fn peppol_status(mut self, value: impl Into<String>) -> Self {
        self.peppol_status = Some(value.into());
        self
    }

    pub fn peppol_detail(mut self, value: impl Into<String>) -> Self {
        self.peppol_detail = Some(value.into());
        self
    }

    pub fn peppol_sent_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.peppol_sent_at = Some(value);
        self
    }

    pub fn peppol_checked_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.peppol_checked_at = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn advance_applied_amount(mut self, value: impl Into<String>) -> Self {
        self.advance_applied_amount = Some(value.into());
        self
    }

    pub fn lines(mut self, value: Vec<InvoicesCreateSalesResponseLinesItem>) -> Self {
        self.lines = Some(value);
        self
    }

    pub fn vat_evidence(mut self, value: InvoicesCreateSalesResponseVatEvidence) -> Self {
        self.vat_evidence = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<InvoicesCreateSalesResponseWarningsItem>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesCreateSalesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](InvoicesCreateSalesResponseBuilder::id)
    /// - [`partner_id`](InvoicesCreateSalesResponseBuilder::partner_id)
    /// - [`r#type`](InvoicesCreateSalesResponseBuilder::r#type)
    /// - [`status`](InvoicesCreateSalesResponseBuilder::status)
    /// - [`payment_status`](InvoicesCreateSalesResponseBuilder::payment_status)
    /// - [`currency`](InvoicesCreateSalesResponseBuilder::currency)
    /// - [`net_total`](InvoicesCreateSalesResponseBuilder::net_total)
    /// - [`vat_total`](InvoicesCreateSalesResponseBuilder::vat_total)
    /// - [`gross_total`](InvoicesCreateSalesResponseBuilder::gross_total)
    /// - [`sales_tax_total`](InvoicesCreateSalesResponseBuilder::sales_tax_total)
    /// - [`paid_amount`](InvoicesCreateSalesResponseBuilder::paid_amount)
    /// - [`advance_vat_on_payment`](InvoicesCreateSalesResponseBuilder::advance_vat_on_payment)
    /// - [`deemed_supplier`](InvoicesCreateSalesResponseBuilder::deemed_supplier)
    /// - [`discount_percent`](InvoicesCreateSalesResponseBuilder::discount_percent)
    /// - [`pay_link_enabled`](InvoicesCreateSalesResponseBuilder::pay_link_enabled)
    /// - [`debt_reminders_enabled`](InvoicesCreateSalesResponseBuilder::debt_reminders_enabled)
    /// - [`created_at`](InvoicesCreateSalesResponseBuilder::created_at)
    /// - [`updated_at`](InvoicesCreateSalesResponseBuilder::updated_at)
    /// - [`lines`](InvoicesCreateSalesResponseBuilder::lines)
    /// - [`warnings`](InvoicesCreateSalesResponseBuilder::warnings)
    pub fn build(self) -> Result<InvoicesCreateSalesResponse, BuildError> {
        Ok(InvoicesCreateSalesResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            partner_id: self
                .partner_id
                .ok_or_else(|| BuildError::missing_field("partner_id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            payment_status: self
                .payment_status
                .ok_or_else(|| BuildError::missing_field("payment_status"))?,
            series: self.series,
            number: self.number,
            full_number: self.full_number,
            issue_date: self.issue_date,
            due_date: self.due_date,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            fx_rate: self.fx_rate,
            net_total: self
                .net_total
                .ok_or_else(|| BuildError::missing_field("net_total"))?,
            vat_total: self
                .vat_total
                .ok_or_else(|| BuildError::missing_field("vat_total"))?,
            gross_total: self
                .gross_total
                .ok_or_else(|| BuildError::missing_field("gross_total"))?,
            sales_tax_percent: self.sales_tax_percent,
            sales_tax_total: self
                .sales_tax_total
                .ok_or_else(|| BuildError::missing_field("sales_tax_total"))?,
            sales_tax_jurisdiction: self.sales_tax_jurisdiction,
            sales_tax_exemption_id: self.sales_tax_exemption_id,
            delivery_address: self.delivery_address,
            paid_amount: self
                .paid_amount
                .ok_or_else(|| BuildError::missing_field("paid_amount"))?,
            advance_vat_on_payment: self
                .advance_vat_on_payment
                .ok_or_else(|| BuildError::missing_field("advance_vat_on_payment"))?,
            journal_transaction_id: self.journal_transaction_id,
            reversed_at: self.reversed_at,
            reversal_journal_transaction_id: self.reversal_journal_transaction_id,
            reversal_reason: self.reversal_reason,
            applied_to_invoice_id: self.applied_to_invoice_id,
            credited_invoice_id: self.credited_invoice_id,
            credited_invoice_reference: self.credited_invoice_reference,
            credited_invoice_date: self.credited_invoice_date,
            agreement_id: self.agreement_id,
            vat_scheme: self.vat_scheme,
            intrastat_transport_mode: self.intrastat_transport_mode,
            intrastat_delivery_terms: self.intrastat_delivery_terms,
            intrastat_region: self.intrastat_region,
            intrastat_nature_of_transaction: self.intrastat_nature_of_transaction,
            vat_country_code: self.vat_country_code,
            deemed_supplier: self
                .deemed_supplier
                .ok_or_else(|| BuildError::missing_field("deemed_supplier"))?,
            notes: self.notes,
            document_ref: self.document_ref,
            operation_type_id: self.operation_type_id,
            document_series_id: self.document_series_id,
            series_label: self.series_label,
            discount_percent: self
                .discount_percent
                .ok_or_else(|| BuildError::missing_field("discount_percent"))?,
            order_number: self.order_number,
            advance_order: self.advance_order,
            issued_by_name: self.issued_by_name,
            issued_by_title: self.issued_by_title,
            received_by_name: self.received_by_name,
            received_by_title: self.received_by_title,
            locale: self.locale,
            recurring_invoice_id: self.recurring_invoice_id,
            locked_at: self.locked_at,
            locked_by: self.locked_by,
            pay_token: self.pay_token,
            pay_link_enabled: self
                .pay_link_enabled
                .ok_or_else(|| BuildError::missing_field("pay_link_enabled"))?,
            debt_reminders_enabled: self
                .debt_reminders_enabled
                .ok_or_else(|| BuildError::missing_field("debt_reminders_enabled"))?,
            einvoice_system: self.einvoice_system,
            einvoice_transport: self.einvoice_transport,
            einvoice_message_id: self.einvoice_message_id,
            einvoice_number: self.einvoice_number,
            einvoice_status: self.einvoice_status,
            einvoice_detail: self.einvoice_detail,
            einvoice_sent_at: self.einvoice_sent_at,
            einvoice_checked_at: self.einvoice_checked_at,
            peppol_message_id: self.peppol_message_id,
            peppol_status: self.peppol_status,
            peppol_detail: self.peppol_detail,
            peppol_sent_at: self.peppol_sent_at,
            peppol_checked_at: self.peppol_checked_at,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            advance_applied_amount: self.advance_applied_amount,
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
            vat_evidence: self.vat_evidence,
            warnings: self
                .warnings
                .ok_or_else(|| BuildError::missing_field("warnings"))?,
        })
    }
}
