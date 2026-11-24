pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsResponseInputAnnex6 {
    /// Part II rows; their sum is 6000
    #[serde(rename = "relatedParties")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_parties:
        Option<Vec<EeTsdAnnexesGetDeclarationsResponseInputAnnex6RelatedPartiesItem>>,
    /// 6010: fines and penalty payments imposed by law
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fines: Option<String>,
    /// 6020: interest paid under the Taxation Act
    #[serde(rename = "taxInterest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_interest: Option<String>,
    /// 6030: value of confiscated property
    #[serde(rename = "confiscatedProperty")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confiscated_property: Option<String>,
    /// 6040: environmental charges at the elevated rate and damage compensation
    #[serde(rename = "environmentalCharges")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environmental_charges: Option<String>,
    /// 6050: bribes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bribes: Option<String>,
    /// 6060: entrance and membership fees of non-profits not related to the business
    #[serde(rename = "membershipFees")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub membership_fees: Option<String>,
    /// 6070: payments without a source document meeting the requirements
    #[serde(rename = "undocumentedPayments")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undocumented_payments: Option<String>,
    /// 6080: non-business obligations, assets and services, excess borrowing costs and the other amounts of the code
    #[serde(rename = "nonBusinessExpenses")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_business_expenses: Option<String>,
    /// 6090: securities of a legal person in a low tax rate territory
    #[serde(rename = "lowTaxSecurities")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_tax_securities: Option<String>,
    /// 6100: holdings in a legal person in a low tax rate territory
    #[serde(rename = "lowTaxHoldings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_tax_holdings: Option<String>,
    /// 6110: penalties and damages paid to such a legal person
    #[serde(rename = "lowTaxPenalties")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_tax_penalties: Option<String>,
    /// 6120: loans, prepayments and claims against such a legal person
    #[serde(rename = "lowTaxLoans")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_tax_loans: Option<String>,
    /// 6130: credit institutions only
    #[serde(rename = "creditInstitutionLosses")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_institution_losses: Option<String>,
    /// 6140: reductions of an amount taxed on an earlier annex 6 (TuMS § 54 lg 6)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reductions: Option<Vec<EeTsdAnnexesGetDeclarationsResponseInputAnnex6ReductionsItem>>,
}

impl EeTsdAnnexesGetDeclarationsResponseInputAnnex6 {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsResponseInputAnnex6Builder {
        <EeTsdAnnexesGetDeclarationsResponseInputAnnex6Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsResponseInputAnnex6Builder {
    related_parties: Option<Vec<EeTsdAnnexesGetDeclarationsResponseInputAnnex6RelatedPartiesItem>>,
    fines: Option<String>,
    tax_interest: Option<String>,
    confiscated_property: Option<String>,
    environmental_charges: Option<String>,
    bribes: Option<String>,
    membership_fees: Option<String>,
    undocumented_payments: Option<String>,
    non_business_expenses: Option<String>,
    low_tax_securities: Option<String>,
    low_tax_holdings: Option<String>,
    low_tax_penalties: Option<String>,
    low_tax_loans: Option<String>,
    credit_institution_losses: Option<String>,
    reductions: Option<Vec<EeTsdAnnexesGetDeclarationsResponseInputAnnex6ReductionsItem>>,
}

impl EeTsdAnnexesGetDeclarationsResponseInputAnnex6Builder {
    pub fn related_parties(
        mut self,
        value: Vec<EeTsdAnnexesGetDeclarationsResponseInputAnnex6RelatedPartiesItem>,
    ) -> Self {
        self.related_parties = Some(value);
        self
    }

    pub fn fines(mut self, value: impl Into<String>) -> Self {
        self.fines = Some(value.into());
        self
    }

    pub fn tax_interest(mut self, value: impl Into<String>) -> Self {
        self.tax_interest = Some(value.into());
        self
    }

    pub fn confiscated_property(mut self, value: impl Into<String>) -> Self {
        self.confiscated_property = Some(value.into());
        self
    }

    pub fn environmental_charges(mut self, value: impl Into<String>) -> Self {
        self.environmental_charges = Some(value.into());
        self
    }

    pub fn bribes(mut self, value: impl Into<String>) -> Self {
        self.bribes = Some(value.into());
        self
    }

    pub fn membership_fees(mut self, value: impl Into<String>) -> Self {
        self.membership_fees = Some(value.into());
        self
    }

    pub fn undocumented_payments(mut self, value: impl Into<String>) -> Self {
        self.undocumented_payments = Some(value.into());
        self
    }

    pub fn non_business_expenses(mut self, value: impl Into<String>) -> Self {
        self.non_business_expenses = Some(value.into());
        self
    }

    pub fn low_tax_securities(mut self, value: impl Into<String>) -> Self {
        self.low_tax_securities = Some(value.into());
        self
    }

    pub fn low_tax_holdings(mut self, value: impl Into<String>) -> Self {
        self.low_tax_holdings = Some(value.into());
        self
    }

    pub fn low_tax_penalties(mut self, value: impl Into<String>) -> Self {
        self.low_tax_penalties = Some(value.into());
        self
    }

    pub fn low_tax_loans(mut self, value: impl Into<String>) -> Self {
        self.low_tax_loans = Some(value.into());
        self
    }

    pub fn credit_institution_losses(mut self, value: impl Into<String>) -> Self {
        self.credit_institution_losses = Some(value.into());
        self
    }

    pub fn reductions(
        mut self,
        value: Vec<EeTsdAnnexesGetDeclarationsResponseInputAnnex6ReductionsItem>,
    ) -> Self {
        self.reductions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsResponseInputAnnex6`].
    pub fn build(self) -> Result<EeTsdAnnexesGetDeclarationsResponseInputAnnex6, BuildError> {
        Ok(EeTsdAnnexesGetDeclarationsResponseInputAnnex6 {
            related_parties: self.related_parties,
            fines: self.fines,
            tax_interest: self.tax_interest,
            confiscated_property: self.confiscated_property,
            environmental_charges: self.environmental_charges,
            bribes: self.bribes,
            membership_fees: self.membership_fees,
            undocumented_payments: self.undocumented_payments,
            non_business_expenses: self.non_business_expenses,
            low_tax_securities: self.low_tax_securities,
            low_tax_holdings: self.low_tax_holdings,
            low_tax_penalties: self.low_tax_penalties,
            low_tax_loans: self.low_tax_loans,
            credit_institution_losses: self.credit_institution_losses,
            reductions: self.reductions,
        })
    }
}
