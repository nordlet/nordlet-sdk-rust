pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum GbP11DItemsListDeclarationsResponseItemsItemItem {
    #[serde(rename = "asset-transferred")]
    #[non_exhaustive]
    AssetTransferred {
        asset: GbP11DItemsListDeclarationsResponseItemsItemItemAssetTransferredAsset,
        #[serde(rename = "otherDescription")]
        #[serde(skip_serializing_if = "Option::is_none")]
        other_description: Option<String>,
        #[serde(default)]
        cost: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "payment")]
    #[non_exhaustive]
    Payment {
        payment: GbP11DItemsListDeclarationsResponseItemsItemItemPaymentPayment,
        #[serde(rename = "otherDescription")]
        #[serde(skip_serializing_if = "Option::is_none")]
        other_description: Option<String>,
        #[serde(default)]
        amount: String,
    },

    #[serde(rename = "tax-on-notional-payments")]
    #[non_exhaustive]
    TaxOnNotionalPayments {
        #[serde(default)]
        amount: String,
    },

    #[serde(rename = "vouchers-or-credit-cards")]
    #[non_exhaustive]
    VouchersOrCreditCards {
        #[serde(default)]
        gross: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "living-accommodation")]
    #[non_exhaustive]
    LivingAccommodation {
        #[serde(default)]
        amount: String,
    },

    #[serde(rename = "mileage-allowance")]
    #[non_exhaustive]
    MileageAllowance {
        #[serde(default)]
        amount: String,
    },

    #[serde(rename = "car")]
    #[non_exhaustive]
    Car {
        #[serde(default)]
        make: String,
        #[serde(default)]
        registered: NaiveDate,
        #[serde(rename = "availableFrom")]
        #[serde(skip_serializing_if = "Option::is_none")]
        available_from: Option<NaiveDate>,
        #[serde(rename = "availableTo")]
        #[serde(skip_serializing_if = "Option::is_none")]
        available_to: Option<NaiveDate>,
        #[serde(rename = "engineSize")]
        #[serde(skip_serializing_if = "Option::is_none")]
        engine_size: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        fuel: Option<GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel>,
        #[serde(skip_serializing_if = "Option::is_none")]
        co2: Option<i64>,
        #[serde(rename = "zeroEmissionMileage")]
        #[serde(skip_serializing_if = "Option::is_none")]
        zero_emission_mileage: Option<i64>,
        #[serde(rename = "noApprovedCo2")]
        #[serde(skip_serializing_if = "Option::is_none")]
        no_approved_co2: Option<bool>,
        #[serde(rename = "listPrice")]
        #[serde(default)]
        list_price: String,
        #[serde(default)]
        accessories: String,
        #[serde(rename = "capitalContribution")]
        #[serde(default)]
        capital_contribution: String,
        #[serde(rename = "privateUsePayment")]
        #[serde(default)]
        private_use_payment: String,
        #[serde(rename = "fuelWithdrawn")]
        #[serde(skip_serializing_if = "Option::is_none")]
        fuel_withdrawn: Option<NaiveDate>,
        #[serde(rename = "fuelReinstated")]
        #[serde(skip_serializing_if = "Option::is_none")]
        fuel_reinstated: Option<bool>,
        #[serde(default)]
        amount: String,
        #[serde(rename = "fuelAmount")]
        #[serde(skip_serializing_if = "Option::is_none")]
        fuel_amount: Option<String>,
    },

    #[serde(rename = "vans")]
    #[non_exhaustive]
    Vans {
        #[serde(default)]
        amount: String,
        #[serde(rename = "fuelAmount")]
        #[serde(skip_serializing_if = "Option::is_none")]
        fuel_amount: Option<String>,
    },

    #[serde(rename = "loan")]
    #[non_exhaustive]
    Loan {
        #[serde(rename = "jointBorrowers")]
        #[serde(default)]
        joint_borrowers: i64,
        #[serde(rename = "outstandingStart")]
        #[serde(default)]
        outstanding_start: String,
        #[serde(rename = "outstandingEnd")]
        #[serde(default)]
        outstanding_end: String,
        #[serde(rename = "maximumOutstanding")]
        #[serde(default)]
        maximum_outstanding: String,
        #[serde(rename = "interestPaid")]
        #[serde(default)]
        interest_paid: String,
        #[serde(rename = "madeOn")]
        #[serde(skip_serializing_if = "Option::is_none")]
        made_on: Option<NaiveDate>,
        #[serde(rename = "dischargedOn")]
        #[serde(skip_serializing_if = "Option::is_none")]
        discharged_on: Option<NaiveDate>,
        #[serde(default)]
        amount: String,
    },

    #[serde(rename = "medical")]
    #[non_exhaustive]
    Medical {
        #[serde(default)]
        cost: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "relocation")]
    #[non_exhaustive]
    Relocation {
        #[serde(default)]
        amount: String,
    },

    #[serde(rename = "services")]
    #[non_exhaustive]
    Services {
        #[serde(default)]
        cost: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "asset-available")]
    #[non_exhaustive]
    AssetAvailable {
        asset: GbP11DItemsListDeclarationsResponseItemsItemItemAssetAvailableAsset,
        #[serde(rename = "otherDescription")]
        #[serde(skip_serializing_if = "Option::is_none")]
        other_description: Option<String>,
        #[serde(rename = "annualValue")]
        #[serde(default)]
        annual_value: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "other-class-1a")]
    #[non_exhaustive]
    OtherClass1A {
        item: GbP11DItemsListDeclarationsResponseItemsItemItemOtherClass1AItem,
        #[serde(rename = "otherDescription")]
        #[serde(skip_serializing_if = "Option::is_none")]
        other_description: Option<String>,
        #[serde(default)]
        cost: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "other-non-class-1a")]
    #[non_exhaustive]
    OtherNonClass1A {
        item: GbP11DItemsListDeclarationsResponseItemsItemItemOtherNonClass1AItem,
        #[serde(rename = "otherDescription")]
        #[serde(skip_serializing_if = "Option::is_none")]
        other_description: Option<String>,
        #[serde(default)]
        cost: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "tax-paid-not-deducted")]
    #[non_exhaustive]
    TaxPaidNotDeducted {
        #[serde(default)]
        amount: String,
    },

    #[serde(rename = "expenses-travel-and-subsistence")]
    #[non_exhaustive]
    ExpensesTravelAndSubsistence {
        #[serde(default)]
        cost: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "expenses-entertainment")]
    #[non_exhaustive]
    ExpensesEntertainment {
        #[serde(rename = "tradingOrganisation")]
        #[serde(default)]
        trading_organisation: bool,
        #[serde(default)]
        cost: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "expenses-home-telephone")]
    #[non_exhaustive]
    ExpensesHomeTelephone {
        #[serde(default)]
        cost: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "expenses-non-qualifying-relocation")]
    #[non_exhaustive]
    ExpensesNonQualifyingRelocation {
        #[serde(default)]
        cost: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    #[serde(rename = "expenses-other")]
    #[non_exhaustive]
    ExpensesOther {
        #[serde(default)]
        description: String,
        #[serde(default)]
        cost: String,
        #[serde(rename = "madeGood")]
        #[serde(default)]
        made_good: String,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl GbP11DItemsListDeclarationsResponseItemsItemItem {
    pub fn asset_transferred(
        asset: GbP11DItemsListDeclarationsResponseItemsItemItemAssetTransferredAsset,
        cost: String,
        made_good: String,
    ) -> Self {
        Self::AssetTransferred {
            asset,
            other_description: None,
            cost,
            made_good,
        }
    }

    pub fn payment(
        payment: GbP11DItemsListDeclarationsResponseItemsItemItemPaymentPayment,
        amount: String,
    ) -> Self {
        Self::Payment {
            payment,
            other_description: None,
            amount,
        }
    }

    pub fn tax_on_notional_payments(amount: String) -> Self {
        Self::TaxOnNotionalPayments { amount }
    }

    pub fn vouchers_or_credit_cards(gross: String, made_good: String) -> Self {
        Self::VouchersOrCreditCards { gross, made_good }
    }

    pub fn living_accommodation(amount: String) -> Self {
        Self::LivingAccommodation { amount }
    }

    pub fn mileage_allowance(amount: String) -> Self {
        Self::MileageAllowance { amount }
    }

    pub fn car(
        make: String,
        registered: NaiveDate,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        amount: String,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from: None,
            available_to: None,
            engine_size: None,
            fuel: None,
            co2: None,
            zero_emission_mileage: None,
            no_approved_co2: None,
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn: None,
            fuel_reinstated: None,
            amount,
            fuel_amount: None,
        }
    }

    pub fn vans(amount: String) -> Self {
        Self::Vans {
            amount,
            fuel_amount: None,
        }
    }

    pub fn loan(
        joint_borrowers: i64,
        outstanding_start: String,
        outstanding_end: String,
        maximum_outstanding: String,
        interest_paid: String,
        amount: String,
    ) -> Self {
        Self::Loan {
            joint_borrowers,
            outstanding_start,
            outstanding_end,
            maximum_outstanding,
            interest_paid,
            made_on: None,
            discharged_on: None,
            amount,
        }
    }

    pub fn medical(cost: String, made_good: String) -> Self {
        Self::Medical { cost, made_good }
    }

    pub fn relocation(amount: String) -> Self {
        Self::Relocation { amount }
    }

    pub fn services(cost: String, made_good: String) -> Self {
        Self::Services { cost, made_good }
    }

    pub fn asset_available(
        asset: GbP11DItemsListDeclarationsResponseItemsItemItemAssetAvailableAsset,
        annual_value: String,
        made_good: String,
    ) -> Self {
        Self::AssetAvailable {
            asset,
            other_description: None,
            annual_value,
            made_good,
        }
    }

    pub fn other_class1a(
        item: GbP11DItemsListDeclarationsResponseItemsItemItemOtherClass1AItem,
        cost: String,
        made_good: String,
    ) -> Self {
        Self::OtherClass1A {
            item,
            other_description: None,
            cost,
            made_good,
        }
    }

    pub fn other_non_class1a(
        item: GbP11DItemsListDeclarationsResponseItemsItemItemOtherNonClass1AItem,
        cost: String,
        made_good: String,
    ) -> Self {
        Self::OtherNonClass1A {
            item,
            other_description: None,
            cost,
            made_good,
        }
    }

    pub fn tax_paid_not_deducted(amount: String) -> Self {
        Self::TaxPaidNotDeducted { amount }
    }

    pub fn expenses_travel_and_subsistence(cost: String, made_good: String) -> Self {
        Self::ExpensesTravelAndSubsistence { cost, made_good }
    }

    pub fn expenses_entertainment(
        trading_organisation: bool,
        cost: String,
        made_good: String,
    ) -> Self {
        Self::ExpensesEntertainment {
            trading_organisation,
            cost,
            made_good,
        }
    }

    pub fn expenses_home_telephone(cost: String, made_good: String) -> Self {
        Self::ExpensesHomeTelephone { cost, made_good }
    }

    pub fn expenses_non_qualifying_relocation(cost: String, made_good: String) -> Self {
        Self::ExpensesNonQualifyingRelocation { cost, made_good }
    }

    pub fn expenses_other(description: String, cost: String, made_good: String) -> Self {
        Self::ExpensesOther {
            description,
            cost,
            made_good,
        }
    }

    pub fn asset_transferred_with_other_description(
        asset: GbP11DItemsListDeclarationsResponseItemsItemItemAssetTransferredAsset,
        other_description: String,
        cost: String,
        made_good: String,
    ) -> Self {
        Self::AssetTransferred {
            asset,
            other_description: Some(other_description),
            cost,
            made_good,
        }
    }

    pub fn payment_with_other_description(
        payment: GbP11DItemsListDeclarationsResponseItemsItemItemPaymentPayment,
        other_description: String,
        amount: String,
    ) -> Self {
        Self::Payment {
            payment,
            other_description: Some(other_description),
            amount,
        }
    }

    pub fn car_with_available_from(
        make: String,
        registered: NaiveDate,
        available_from: NaiveDate,
        available_to: Option<NaiveDate>,
        engine_size: Option<i64>,
        fuel: Option<GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel>,
        co2: Option<i64>,
        zero_emission_mileage: Option<i64>,
        no_approved_co2: Option<bool>,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        fuel_withdrawn: Option<NaiveDate>,
        fuel_reinstated: Option<bool>,
        amount: String,
        fuel_amount: Option<String>,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from: Some(available_from),
            available_to,
            engine_size,
            fuel,
            co2,
            zero_emission_mileage,
            no_approved_co2,
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn,
            fuel_reinstated,
            amount,
            fuel_amount,
        }
    }

    pub fn car_with_available_to(
        make: String,
        registered: NaiveDate,
        available_from: Option<NaiveDate>,
        available_to: NaiveDate,
        engine_size: Option<i64>,
        fuel: Option<GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel>,
        co2: Option<i64>,
        zero_emission_mileage: Option<i64>,
        no_approved_co2: Option<bool>,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        fuel_withdrawn: Option<NaiveDate>,
        fuel_reinstated: Option<bool>,
        amount: String,
        fuel_amount: Option<String>,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from,
            available_to: Some(available_to),
            engine_size,
            fuel,
            co2,
            zero_emission_mileage,
            no_approved_co2,
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn,
            fuel_reinstated,
            amount,
            fuel_amount,
        }
    }

    pub fn car_with_engine_size(
        make: String,
        registered: NaiveDate,
        available_from: Option<NaiveDate>,
        available_to: Option<NaiveDate>,
        engine_size: i64,
        fuel: Option<GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel>,
        co2: Option<i64>,
        zero_emission_mileage: Option<i64>,
        no_approved_co2: Option<bool>,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        fuel_withdrawn: Option<NaiveDate>,
        fuel_reinstated: Option<bool>,
        amount: String,
        fuel_amount: Option<String>,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from,
            available_to,
            engine_size: Some(engine_size),
            fuel,
            co2,
            zero_emission_mileage,
            no_approved_co2,
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn,
            fuel_reinstated,
            amount,
            fuel_amount,
        }
    }

    pub fn car_with_fuel(
        make: String,
        registered: NaiveDate,
        available_from: Option<NaiveDate>,
        available_to: Option<NaiveDate>,
        engine_size: Option<i64>,
        fuel: GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel,
        co2: Option<i64>,
        zero_emission_mileage: Option<i64>,
        no_approved_co2: Option<bool>,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        fuel_withdrawn: Option<NaiveDate>,
        fuel_reinstated: Option<bool>,
        amount: String,
        fuel_amount: Option<String>,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from,
            available_to,
            engine_size,
            fuel: Some(fuel),
            co2,
            zero_emission_mileage,
            no_approved_co2,
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn,
            fuel_reinstated,
            amount,
            fuel_amount,
        }
    }

    pub fn car_with_co2(
        make: String,
        registered: NaiveDate,
        available_from: Option<NaiveDate>,
        available_to: Option<NaiveDate>,
        engine_size: Option<i64>,
        fuel: Option<GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel>,
        co2: i64,
        zero_emission_mileage: Option<i64>,
        no_approved_co2: Option<bool>,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        fuel_withdrawn: Option<NaiveDate>,
        fuel_reinstated: Option<bool>,
        amount: String,
        fuel_amount: Option<String>,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from,
            available_to,
            engine_size,
            fuel,
            co2: Some(co2),
            zero_emission_mileage,
            no_approved_co2,
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn,
            fuel_reinstated,
            amount,
            fuel_amount,
        }
    }

    pub fn car_with_zero_emission_mileage(
        make: String,
        registered: NaiveDate,
        available_from: Option<NaiveDate>,
        available_to: Option<NaiveDate>,
        engine_size: Option<i64>,
        fuel: Option<GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel>,
        co2: Option<i64>,
        zero_emission_mileage: i64,
        no_approved_co2: Option<bool>,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        fuel_withdrawn: Option<NaiveDate>,
        fuel_reinstated: Option<bool>,
        amount: String,
        fuel_amount: Option<String>,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from,
            available_to,
            engine_size,
            fuel,
            co2,
            zero_emission_mileage: Some(zero_emission_mileage),
            no_approved_co2,
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn,
            fuel_reinstated,
            amount,
            fuel_amount,
        }
    }

    pub fn car_with_no_approved_co2(
        make: String,
        registered: NaiveDate,
        available_from: Option<NaiveDate>,
        available_to: Option<NaiveDate>,
        engine_size: Option<i64>,
        fuel: Option<GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel>,
        co2: Option<i64>,
        zero_emission_mileage: Option<i64>,
        no_approved_co2: bool,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        fuel_withdrawn: Option<NaiveDate>,
        fuel_reinstated: Option<bool>,
        amount: String,
        fuel_amount: Option<String>,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from,
            available_to,
            engine_size,
            fuel,
            co2,
            zero_emission_mileage,
            no_approved_co2: Some(no_approved_co2),
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn,
            fuel_reinstated,
            amount,
            fuel_amount,
        }
    }

    pub fn car_with_fuel_withdrawn(
        make: String,
        registered: NaiveDate,
        available_from: Option<NaiveDate>,
        available_to: Option<NaiveDate>,
        engine_size: Option<i64>,
        fuel: Option<GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel>,
        co2: Option<i64>,
        zero_emission_mileage: Option<i64>,
        no_approved_co2: Option<bool>,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        fuel_withdrawn: NaiveDate,
        fuel_reinstated: Option<bool>,
        amount: String,
        fuel_amount: Option<String>,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from,
            available_to,
            engine_size,
            fuel,
            co2,
            zero_emission_mileage,
            no_approved_co2,
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn: Some(fuel_withdrawn),
            fuel_reinstated,
            amount,
            fuel_amount,
        }
    }

    pub fn car_with_fuel_reinstated(
        make: String,
        registered: NaiveDate,
        available_from: Option<NaiveDate>,
        available_to: Option<NaiveDate>,
        engine_size: Option<i64>,
        fuel: Option<GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel>,
        co2: Option<i64>,
        zero_emission_mileage: Option<i64>,
        no_approved_co2: Option<bool>,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        fuel_withdrawn: Option<NaiveDate>,
        fuel_reinstated: bool,
        amount: String,
        fuel_amount: Option<String>,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from,
            available_to,
            engine_size,
            fuel,
            co2,
            zero_emission_mileage,
            no_approved_co2,
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn,
            fuel_reinstated: Some(fuel_reinstated),
            amount,
            fuel_amount,
        }
    }

    pub fn car_with_fuel_amount(
        make: String,
        registered: NaiveDate,
        available_from: Option<NaiveDate>,
        available_to: Option<NaiveDate>,
        engine_size: Option<i64>,
        fuel: Option<GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel>,
        co2: Option<i64>,
        zero_emission_mileage: Option<i64>,
        no_approved_co2: Option<bool>,
        list_price: String,
        accessories: String,
        capital_contribution: String,
        private_use_payment: String,
        fuel_withdrawn: Option<NaiveDate>,
        fuel_reinstated: Option<bool>,
        amount: String,
        fuel_amount: String,
    ) -> Self {
        Self::Car {
            make,
            registered,
            available_from,
            available_to,
            engine_size,
            fuel,
            co2,
            zero_emission_mileage,
            no_approved_co2,
            list_price,
            accessories,
            capital_contribution,
            private_use_payment,
            fuel_withdrawn,
            fuel_reinstated,
            amount,
            fuel_amount: Some(fuel_amount),
        }
    }

    pub fn vans_with_fuel_amount(amount: String, fuel_amount: String) -> Self {
        Self::Vans {
            amount,
            fuel_amount: Some(fuel_amount),
        }
    }

    pub fn loan_with_made_on(
        joint_borrowers: i64,
        outstanding_start: String,
        outstanding_end: String,
        maximum_outstanding: String,
        interest_paid: String,
        made_on: NaiveDate,
        discharged_on: Option<NaiveDate>,
        amount: String,
    ) -> Self {
        Self::Loan {
            joint_borrowers,
            outstanding_start,
            outstanding_end,
            maximum_outstanding,
            interest_paid,
            made_on: Some(made_on),
            discharged_on,
            amount,
        }
    }

    pub fn loan_with_discharged_on(
        joint_borrowers: i64,
        outstanding_start: String,
        outstanding_end: String,
        maximum_outstanding: String,
        interest_paid: String,
        made_on: Option<NaiveDate>,
        discharged_on: NaiveDate,
        amount: String,
    ) -> Self {
        Self::Loan {
            joint_borrowers,
            outstanding_start,
            outstanding_end,
            maximum_outstanding,
            interest_paid,
            made_on,
            discharged_on: Some(discharged_on),
            amount,
        }
    }

    pub fn asset_available_with_other_description(
        asset: GbP11DItemsListDeclarationsResponseItemsItemItemAssetAvailableAsset,
        other_description: String,
        annual_value: String,
        made_good: String,
    ) -> Self {
        Self::AssetAvailable {
            asset,
            other_description: Some(other_description),
            annual_value,
            made_good,
        }
    }

    pub fn other_class1a_with_other_description(
        item: GbP11DItemsListDeclarationsResponseItemsItemItemOtherClass1AItem,
        other_description: String,
        cost: String,
        made_good: String,
    ) -> Self {
        Self::OtherClass1A {
            item,
            other_description: Some(other_description),
            cost,
            made_good,
        }
    }

    pub fn other_non_class1a_with_other_description(
        item: GbP11DItemsListDeclarationsResponseItemsItemItemOtherNonClass1AItem,
        other_description: String,
        cost: String,
        made_good: String,
    ) -> Self {
        Self::OtherNonClass1A {
            item,
            other_description: Some(other_description),
            cost,
            made_good,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
