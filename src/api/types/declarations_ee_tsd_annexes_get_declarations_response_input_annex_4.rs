pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesGetDeclarationsResponseInputAnnex4 {
    /// 4000: full or partial cover of the employee’s housing costs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub housing: Option<String>,
    /// 4010: insurance premiums not required by law, the employee being the beneficiary
    #[serde(rename = "insurancePremiums")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_premiums: Option<String>,
    /// 4030: compensation for a personal car used for work above the limit
    #[serde(rename = "carCompensationAboveLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_compensation_above_limit: Option<String>,
    /// 4040: an employer vehicle used for non-work purposes (TuMS § 48 lg 8)
    #[serde(rename = "employerVehicle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employer_vehicle: Option<String>,
    /// 4050: other employer property used for non-work purposes
    #[serde(rename = "otherProperty")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_property: Option<String>,
    /// 4061: interest at market terms on a loan given below market interest
    #[serde(rename = "loanMarketInterest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_market_interest: Option<String>,
    /// 4062: interest at the rate of the loan contract
    #[serde(rename = "loanContractInterest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_contract_interest: Option<String>,
    /// 4071: market price of a thing, security, right or service given free or cheap
    #[serde(rename = "transferMarketPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_market_price: Option<String>,
    /// 4072: price applied to it
    #[serde(rename = "transferAppliedPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_applied_price: Option<String>,
    #[serde(rename = "stockOption")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_option: Option<EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOption>,
    /// 4091: price paid for a thing, security, right or service bought above market
    #[serde(rename = "purchaseAppliedPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_applied_price: Option<String>,
    /// 4092: its market price
    #[serde(rename = "purchaseMarketPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_market_price: Option<String>,
    /// 4100: waiver of a monetary claim
    #[serde(rename = "waivedClaims")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waived_claims: Option<String>,
    /// 4110: education costs not directly related to the job
    #[serde(skip_serializing_if = "Option::is_none")]
    pub education: Option<String>,
    /// 4120: health promotion above the yearly exempt amount
    #[serde(rename = "healthPromotion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_promotion: Option<String>,
    /// 4130: other fringe benefits
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
    /// 4150: of the total, not taxed with Estonian income tax
    #[serde(rename = "notTaxedWithIncomeTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_taxed_with_income_tax: Option<String>,
    /// 4160: of the total, not taxed with Estonian social tax
    #[serde(rename = "notTaxedWithSocialTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_taxed_with_social_tax: Option<String>,
}

impl EeTsdAnnexesGetDeclarationsResponseInputAnnex4 {
    pub fn builder() -> EeTsdAnnexesGetDeclarationsResponseInputAnnex4Builder {
        <EeTsdAnnexesGetDeclarationsResponseInputAnnex4Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesGetDeclarationsResponseInputAnnex4Builder {
    housing: Option<String>,
    insurance_premiums: Option<String>,
    car_compensation_above_limit: Option<String>,
    employer_vehicle: Option<String>,
    other_property: Option<String>,
    loan_market_interest: Option<String>,
    loan_contract_interest: Option<String>,
    transfer_market_price: Option<String>,
    transfer_applied_price: Option<String>,
    stock_option: Option<EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOption>,
    purchase_applied_price: Option<String>,
    purchase_market_price: Option<String>,
    waived_claims: Option<String>,
    education: Option<String>,
    health_promotion: Option<String>,
    other: Option<String>,
    not_taxed_with_income_tax: Option<String>,
    not_taxed_with_social_tax: Option<String>,
}

impl EeTsdAnnexesGetDeclarationsResponseInputAnnex4Builder {
    pub fn housing(mut self, value: impl Into<String>) -> Self {
        self.housing = Some(value.into());
        self
    }

    pub fn insurance_premiums(mut self, value: impl Into<String>) -> Self {
        self.insurance_premiums = Some(value.into());
        self
    }

    pub fn car_compensation_above_limit(mut self, value: impl Into<String>) -> Self {
        self.car_compensation_above_limit = Some(value.into());
        self
    }

    pub fn employer_vehicle(mut self, value: impl Into<String>) -> Self {
        self.employer_vehicle = Some(value.into());
        self
    }

    pub fn other_property(mut self, value: impl Into<String>) -> Self {
        self.other_property = Some(value.into());
        self
    }

    pub fn loan_market_interest(mut self, value: impl Into<String>) -> Self {
        self.loan_market_interest = Some(value.into());
        self
    }

    pub fn loan_contract_interest(mut self, value: impl Into<String>) -> Self {
        self.loan_contract_interest = Some(value.into());
        self
    }

    pub fn transfer_market_price(mut self, value: impl Into<String>) -> Self {
        self.transfer_market_price = Some(value.into());
        self
    }

    pub fn transfer_applied_price(mut self, value: impl Into<String>) -> Self {
        self.transfer_applied_price = Some(value.into());
        self
    }

    pub fn stock_option(
        mut self,
        value: EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOption,
    ) -> Self {
        self.stock_option = Some(value);
        self
    }

    pub fn purchase_applied_price(mut self, value: impl Into<String>) -> Self {
        self.purchase_applied_price = Some(value.into());
        self
    }

    pub fn purchase_market_price(mut self, value: impl Into<String>) -> Self {
        self.purchase_market_price = Some(value.into());
        self
    }

    pub fn waived_claims(mut self, value: impl Into<String>) -> Self {
        self.waived_claims = Some(value.into());
        self
    }

    pub fn education(mut self, value: impl Into<String>) -> Self {
        self.education = Some(value.into());
        self
    }

    pub fn health_promotion(mut self, value: impl Into<String>) -> Self {
        self.health_promotion = Some(value.into());
        self
    }

    pub fn other(mut self, value: impl Into<String>) -> Self {
        self.other = Some(value.into());
        self
    }

    pub fn not_taxed_with_income_tax(mut self, value: impl Into<String>) -> Self {
        self.not_taxed_with_income_tax = Some(value.into());
        self
    }

    pub fn not_taxed_with_social_tax(mut self, value: impl Into<String>) -> Self {
        self.not_taxed_with_social_tax = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesGetDeclarationsResponseInputAnnex4`].
    pub fn build(self) -> Result<EeTsdAnnexesGetDeclarationsResponseInputAnnex4, BuildError> {
        Ok(EeTsdAnnexesGetDeclarationsResponseInputAnnex4 {
            housing: self.housing,
            insurance_premiums: self.insurance_premiums,
            car_compensation_above_limit: self.car_compensation_above_limit,
            employer_vehicle: self.employer_vehicle,
            other_property: self.other_property,
            loan_market_interest: self.loan_market_interest,
            loan_contract_interest: self.loan_contract_interest,
            transfer_market_price: self.transfer_market_price,
            transfer_applied_price: self.transfer_applied_price,
            stock_option: self.stock_option,
            purchase_applied_price: self.purchase_applied_price,
            purchase_market_price: self.purchase_market_price,
            waived_claims: self.waived_claims,
            education: self.education,
            health_promotion: self.health_promotion,
            other: self.other,
            not_taxed_with_income_tax: self.not_taxed_with_income_tax,
            not_taxed_with_social_tax: self.not_taxed_with_social_tax,
        })
    }
}
