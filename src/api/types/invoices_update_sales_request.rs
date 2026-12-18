pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InvoicesUpdateSalesRequest {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "partnerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partner_id: Option<String>,
    #[serde(rename = "agreementId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agreement_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(rename = "issueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue_date: Option<NaiveDate>,
    #[serde(rename = "dueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<NaiveDate>,
    #[serde(rename = "vatScheme")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_scheme: Option<InvoicesUpdateSalesRequestVatScheme>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deemed_supplier: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<InvoicesUpdateSalesRequestLocale>,
    #[serde(rename = "payLinkEnabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_link_enabled: Option<bool>,
    #[serde(rename = "debtRemindersEnabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debt_reminders_enabled: Option<bool>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_percent: Option<String>,
    #[serde(rename = "orderNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_number: Option<String>,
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
    #[serde(rename = "salesTaxPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sales_tax_percent: Option<String>,
    /// The US state the sales tax is collected for, as an ISO 3166-2 code such as `US-CA`
    #[serde(rename = "salesTaxJurisdiction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sales_tax_jurisdiction: Option<String>,
    #[serde(rename = "deliveryAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address: Option<InvoicesUpdateSalesRequestDeliveryAddress>,
    /// The order or contract an advance invoice is paid for: each line with the name of the goods or services, its net value and VAT, and the VAT type or rate, in the currency of the advance invoice. The Polish KSeF FA(3) file of an advance invoice writes it as the Zamowienie element (VAT Act art. 106f ust. 1 pkt 4). Only on an advance invoice (422).
    #[serde(rename = "advanceOrder")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advance_order: Option<InvoicesUpdateSalesRequestAdvanceOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<InvoicesUpdateSalesRequestLinesItem>>,
}

impl InvoicesUpdateSalesRequest {
    pub fn builder() -> InvoicesUpdateSalesRequestBuilder {
        <InvoicesUpdateSalesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesUpdateSalesRequestBuilder {
    id: Option<String>,
    partner_id: Option<String>,
    agreement_id: Option<String>,
    currency: Option<String>,
    issue_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    vat_scheme: Option<InvoicesUpdateSalesRequestVatScheme>,
    intrastat_transport_mode: Option<String>,
    intrastat_delivery_terms: Option<String>,
    intrastat_region: Option<String>,
    intrastat_nature_of_transaction: Option<String>,
    vat_country_code: Option<String>,
    deemed_supplier: Option<bool>,
    notes: Option<String>,
    locale: Option<InvoicesUpdateSalesRequestLocale>,
    pay_link_enabled: Option<bool>,
    debt_reminders_enabled: Option<bool>,
    operation_type_id: Option<String>,
    document_series_id: Option<String>,
    series_label: Option<String>,
    discount_percent: Option<String>,
    order_number: Option<String>,
    issued_by_name: Option<String>,
    issued_by_title: Option<String>,
    received_by_name: Option<String>,
    received_by_title: Option<String>,
    sales_tax_percent: Option<String>,
    sales_tax_jurisdiction: Option<String>,
    delivery_address: Option<InvoicesUpdateSalesRequestDeliveryAddress>,
    advance_order: Option<InvoicesUpdateSalesRequestAdvanceOrder>,
    lines: Option<Vec<InvoicesUpdateSalesRequestLinesItem>>,
}

impl InvoicesUpdateSalesRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn partner_id(mut self, value: impl Into<String>) -> Self {
        self.partner_id = Some(value.into());
        self
    }

    pub fn agreement_id(mut self, value: impl Into<String>) -> Self {
        self.agreement_id = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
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

    pub fn vat_scheme(mut self, value: InvoicesUpdateSalesRequestVatScheme) -> Self {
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

    pub fn locale(mut self, value: InvoicesUpdateSalesRequestLocale) -> Self {
        self.locale = Some(value);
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

    pub fn sales_tax_percent(mut self, value: impl Into<String>) -> Self {
        self.sales_tax_percent = Some(value.into());
        self
    }

    pub fn sales_tax_jurisdiction(mut self, value: impl Into<String>) -> Self {
        self.sales_tax_jurisdiction = Some(value.into());
        self
    }

    pub fn delivery_address(mut self, value: InvoicesUpdateSalesRequestDeliveryAddress) -> Self {
        self.delivery_address = Some(value);
        self
    }

    pub fn advance_order(mut self, value: InvoicesUpdateSalesRequestAdvanceOrder) -> Self {
        self.advance_order = Some(value);
        self
    }

    pub fn lines(mut self, value: Vec<InvoicesUpdateSalesRequestLinesItem>) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesUpdateSalesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](InvoicesUpdateSalesRequestBuilder::id)
    pub fn build(self) -> Result<InvoicesUpdateSalesRequest, BuildError> {
        Ok(InvoicesUpdateSalesRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            partner_id: self.partner_id,
            agreement_id: self.agreement_id,
            currency: self.currency,
            issue_date: self.issue_date,
            due_date: self.due_date,
            vat_scheme: self.vat_scheme,
            intrastat_transport_mode: self.intrastat_transport_mode,
            intrastat_delivery_terms: self.intrastat_delivery_terms,
            intrastat_region: self.intrastat_region,
            intrastat_nature_of_transaction: self.intrastat_nature_of_transaction,
            vat_country_code: self.vat_country_code,
            deemed_supplier: self.deemed_supplier,
            notes: self.notes,
            locale: self.locale,
            pay_link_enabled: self.pay_link_enabled,
            debt_reminders_enabled: self.debt_reminders_enabled,
            operation_type_id: self.operation_type_id,
            document_series_id: self.document_series_id,
            series_label: self.series_label,
            discount_percent: self.discount_percent,
            order_number: self.order_number,
            issued_by_name: self.issued_by_name,
            issued_by_title: self.issued_by_title,
            received_by_name: self.received_by_name,
            received_by_title: self.received_by_title,
            sales_tax_percent: self.sales_tax_percent,
            sales_tax_jurisdiction: self.sales_tax_jurisdiction,
            delivery_address: self.delivery_address,
            advance_order: self.advance_order,
            lines: self.lines,
        })
    }
}
