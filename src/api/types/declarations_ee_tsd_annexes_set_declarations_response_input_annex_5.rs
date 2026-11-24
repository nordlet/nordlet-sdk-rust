pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EeTsdAnnexesSetDeclarationsResponseInputAnnex5 {
    /// 5000: gifts and donations of the month, except those of 5010
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gifts: Option<String>,
    /// 5010: gifts and donations of the month to persons on the TuMS § 11 lg 1 list or § 11 lg 10 associations (0 when none)
    #[serde(rename = "giftsToListedPersons")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gifts_to_listed_persons: Option<String>,
    /// TuMS § 49 lg 2 limit used this month for 5020: `socialTax` 3 % of the personalised social-taxed payments of the year (5030), `profit` 10 % of the last financial year’s profit (5040, 5050); the choice of December is final
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<EeTsdAnnexesSetDeclarationsResponseInputAnnex5Limit>,
    /// 5040: profit of the last financial year ended by 1 January, own profit only (0 for a loss); needed with `profit`
    #[serde(rename = "lastYearProfit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_year_profit: Option<String>,
    /// 5100: costs of the month for food, transport, accommodation or entertainment of guests or partners (0 to use the cumulative recalculation without spending)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entertainment: Option<String>,
    /// 5180: part II, taxable gifts and donations of a person on the TuMS § 11 lg 1 list; excludes the part I fields
    #[serde(rename = "listedPersonTaxableGifts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listed_person_taxable_gifts: Option<String>,
}

impl EeTsdAnnexesSetDeclarationsResponseInputAnnex5 {
    pub fn builder() -> EeTsdAnnexesSetDeclarationsResponseInputAnnex5Builder {
        <EeTsdAnnexesSetDeclarationsResponseInputAnnex5Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EeTsdAnnexesSetDeclarationsResponseInputAnnex5Builder {
    gifts: Option<String>,
    gifts_to_listed_persons: Option<String>,
    limit: Option<EeTsdAnnexesSetDeclarationsResponseInputAnnex5Limit>,
    last_year_profit: Option<String>,
    entertainment: Option<String>,
    listed_person_taxable_gifts: Option<String>,
}

impl EeTsdAnnexesSetDeclarationsResponseInputAnnex5Builder {
    pub fn gifts(mut self, value: impl Into<String>) -> Self {
        self.gifts = Some(value.into());
        self
    }

    pub fn gifts_to_listed_persons(mut self, value: impl Into<String>) -> Self {
        self.gifts_to_listed_persons = Some(value.into());
        self
    }

    pub fn limit(mut self, value: EeTsdAnnexesSetDeclarationsResponseInputAnnex5Limit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn last_year_profit(mut self, value: impl Into<String>) -> Self {
        self.last_year_profit = Some(value.into());
        self
    }

    pub fn entertainment(mut self, value: impl Into<String>) -> Self {
        self.entertainment = Some(value.into());
        self
    }

    pub fn listed_person_taxable_gifts(mut self, value: impl Into<String>) -> Self {
        self.listed_person_taxable_gifts = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EeTsdAnnexesSetDeclarationsResponseInputAnnex5`].
    pub fn build(self) -> Result<EeTsdAnnexesSetDeclarationsResponseInputAnnex5, BuildError> {
        Ok(EeTsdAnnexesSetDeclarationsResponseInputAnnex5 {
            gifts: self.gifts,
            gifts_to_listed_persons: self.gifts_to_listed_persons,
            limit: self.limit,
            last_year_profit: self.last_year_profit,
            entertainment: self.entertainment,
            listed_person_taxable_gifts: self.listed_person_taxable_gifts,
        })
    }
}
