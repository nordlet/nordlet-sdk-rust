pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GbReturnFactsGetDeclarationsResponseFacts {
    #[serde(rename = "companyType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_type: Option<i64>,
    #[serde(rename = "associatedCompanies")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_companies: Option<i64>,
    #[serde(rename = "partnerInFirm")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partner_in_firm: Option<bool>,
    #[serde(rename = "smallCompaniesRegime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub small_companies_regime: Option<bool>,
    #[serde(rename = "auditExemptionSection477")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audit_exemption_section477: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depreciation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amortisation: Option<String>,
    #[serde(rename = "lossOrProfitOnSale")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loss_or_profit_on_sale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entertaining: Option<String>,
    #[serde(rename = "otherAdditions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_additions: Option<String>,
    #[serde(rename = "nonTradingLoanCredits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_trading_loan_credits: Option<String>,
    #[serde(rename = "nonTradingLoanDebits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_trading_loan_debits: Option<String>,
    #[serde(rename = "nonTaxableIncome")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_taxable_income: Option<String>,
    #[serde(rename = "exemptDistributions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exempt_distributions: Option<String>,
    #[serde(rename = "capitalAllowances")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capital_allowances: Option<GbReturnFactsGetDeclarationsResponseFactsCapitalAllowances>,
    #[serde(rename = "balancingCharges")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balancing_charges: Option<GbReturnFactsGetDeclarationsResponseFactsBalancingCharges>,
    #[serde(rename = "tradingLossesBroughtForward")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trading_losses_brought_forward: Option<String>,
    #[serde(rename = "grossChargeableGains")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_chargeable_gains: Option<String>,
    #[serde(rename = "allowableLosses")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowable_losses: Option<String>,
    #[serde(rename = "qualifyingDonations")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualifying_donations: Option<String>,
    #[serde(rename = "taxAlreadyPaid")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_already_paid: Option<String>,
    #[serde(rename = "declarantName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declarant_name: Option<String>,
    #[serde(rename = "declarantStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declarant_status: Option<String>,
    #[serde(rename = "seniorStatutoryAuditor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senior_statutory_auditor: Option<String>,
}

impl GbReturnFactsGetDeclarationsResponseFacts {
    pub fn builder() -> GbReturnFactsGetDeclarationsResponseFactsBuilder {
        <GbReturnFactsGetDeclarationsResponseFactsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GbReturnFactsGetDeclarationsResponseFactsBuilder {
    company_type: Option<i64>,
    associated_companies: Option<i64>,
    partner_in_firm: Option<bool>,
    small_companies_regime: Option<bool>,
    audit_exemption_section477: Option<bool>,
    depreciation: Option<String>,
    amortisation: Option<String>,
    loss_or_profit_on_sale: Option<String>,
    entertaining: Option<String>,
    other_additions: Option<String>,
    non_trading_loan_credits: Option<String>,
    non_trading_loan_debits: Option<String>,
    non_taxable_income: Option<String>,
    exempt_distributions: Option<String>,
    capital_allowances: Option<GbReturnFactsGetDeclarationsResponseFactsCapitalAllowances>,
    balancing_charges: Option<GbReturnFactsGetDeclarationsResponseFactsBalancingCharges>,
    trading_losses_brought_forward: Option<String>,
    gross_chargeable_gains: Option<String>,
    allowable_losses: Option<String>,
    qualifying_donations: Option<String>,
    tax_already_paid: Option<String>,
    declarant_name: Option<String>,
    declarant_status: Option<String>,
    senior_statutory_auditor: Option<String>,
}

impl GbReturnFactsGetDeclarationsResponseFactsBuilder {
    pub fn company_type(mut self, value: i64) -> Self {
        self.company_type = Some(value);
        self
    }

    pub fn associated_companies(mut self, value: i64) -> Self {
        self.associated_companies = Some(value);
        self
    }

    pub fn partner_in_firm(mut self, value: bool) -> Self {
        self.partner_in_firm = Some(value);
        self
    }

    pub fn small_companies_regime(mut self, value: bool) -> Self {
        self.small_companies_regime = Some(value);
        self
    }

    pub fn audit_exemption_section477(mut self, value: bool) -> Self {
        self.audit_exemption_section477 = Some(value);
        self
    }

    pub fn depreciation(mut self, value: impl Into<String>) -> Self {
        self.depreciation = Some(value.into());
        self
    }

    pub fn amortisation(mut self, value: impl Into<String>) -> Self {
        self.amortisation = Some(value.into());
        self
    }

    pub fn loss_or_profit_on_sale(mut self, value: impl Into<String>) -> Self {
        self.loss_or_profit_on_sale = Some(value.into());
        self
    }

    pub fn entertaining(mut self, value: impl Into<String>) -> Self {
        self.entertaining = Some(value.into());
        self
    }

    pub fn other_additions(mut self, value: impl Into<String>) -> Self {
        self.other_additions = Some(value.into());
        self
    }

    pub fn non_trading_loan_credits(mut self, value: impl Into<String>) -> Self {
        self.non_trading_loan_credits = Some(value.into());
        self
    }

    pub fn non_trading_loan_debits(mut self, value: impl Into<String>) -> Self {
        self.non_trading_loan_debits = Some(value.into());
        self
    }

    pub fn non_taxable_income(mut self, value: impl Into<String>) -> Self {
        self.non_taxable_income = Some(value.into());
        self
    }

    pub fn exempt_distributions(mut self, value: impl Into<String>) -> Self {
        self.exempt_distributions = Some(value.into());
        self
    }

    pub fn capital_allowances(
        mut self,
        value: GbReturnFactsGetDeclarationsResponseFactsCapitalAllowances,
    ) -> Self {
        self.capital_allowances = Some(value);
        self
    }

    pub fn balancing_charges(
        mut self,
        value: GbReturnFactsGetDeclarationsResponseFactsBalancingCharges,
    ) -> Self {
        self.balancing_charges = Some(value);
        self
    }

    pub fn trading_losses_brought_forward(mut self, value: impl Into<String>) -> Self {
        self.trading_losses_brought_forward = Some(value.into());
        self
    }

    pub fn gross_chargeable_gains(mut self, value: impl Into<String>) -> Self {
        self.gross_chargeable_gains = Some(value.into());
        self
    }

    pub fn allowable_losses(mut self, value: impl Into<String>) -> Self {
        self.allowable_losses = Some(value.into());
        self
    }

    pub fn qualifying_donations(mut self, value: impl Into<String>) -> Self {
        self.qualifying_donations = Some(value.into());
        self
    }

    pub fn tax_already_paid(mut self, value: impl Into<String>) -> Self {
        self.tax_already_paid = Some(value.into());
        self
    }

    pub fn declarant_name(mut self, value: impl Into<String>) -> Self {
        self.declarant_name = Some(value.into());
        self
    }

    pub fn declarant_status(mut self, value: impl Into<String>) -> Self {
        self.declarant_status = Some(value.into());
        self
    }

    pub fn senior_statutory_auditor(mut self, value: impl Into<String>) -> Self {
        self.senior_statutory_auditor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GbReturnFactsGetDeclarationsResponseFacts`].
    pub fn build(self) -> Result<GbReturnFactsGetDeclarationsResponseFacts, BuildError> {
        Ok(GbReturnFactsGetDeclarationsResponseFacts {
            company_type: self.company_type,
            associated_companies: self.associated_companies,
            partner_in_firm: self.partner_in_firm,
            small_companies_regime: self.small_companies_regime,
            audit_exemption_section477: self.audit_exemption_section477,
            depreciation: self.depreciation,
            amortisation: self.amortisation,
            loss_or_profit_on_sale: self.loss_or_profit_on_sale,
            entertaining: self.entertaining,
            other_additions: self.other_additions,
            non_trading_loan_credits: self.non_trading_loan_credits,
            non_trading_loan_debits: self.non_trading_loan_debits,
            non_taxable_income: self.non_taxable_income,
            exempt_distributions: self.exempt_distributions,
            capital_allowances: self.capital_allowances,
            balancing_charges: self.balancing_charges,
            trading_losses_brought_forward: self.trading_losses_brought_forward,
            gross_chargeable_gains: self.gross_chargeable_gains,
            allowable_losses: self.allowable_losses,
            qualifying_donations: self.qualifying_donations,
            tax_already_paid: self.tax_already_paid,
            declarant_name: self.declarant_name,
            declarant_status: self.declarant_status,
            senior_statutory_auditor: self.senior_statutory_auditor,
        })
    }
}
