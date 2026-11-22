pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GbP11DItemsListDeclarationsResponseItemsItemItemPaymentPayment {
    DomesticBills,
    AccountancyFees,
    PrivateEducation,
    PrivateCarExpenses,
    SeasonTickets,
    Other,
    Multiple,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GbP11DItemsListDeclarationsResponseItemsItemItemPaymentPayment {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::DomesticBills => serializer.serialize_str("domestic bills"),
            Self::AccountancyFees => serializer.serialize_str("accountancy fees"),
            Self::PrivateEducation => serializer.serialize_str("private education"),
            Self::PrivateCarExpenses => serializer.serialize_str("private car expenses"),
            Self::SeasonTickets => serializer.serialize_str("season tickets"),
            Self::Other => serializer.serialize_str("other"),
            Self::Multiple => serializer.serialize_str("multiple"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GbP11DItemsListDeclarationsResponseItemsItemItemPaymentPayment {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "domestic bills" => Ok(Self::DomesticBills),
            "accountancy fees" => Ok(Self::AccountancyFees),
            "private education" => Ok(Self::PrivateEducation),
            "private car expenses" => Ok(Self::PrivateCarExpenses),
            "season tickets" => Ok(Self::SeasonTickets),
            "other" => Ok(Self::Other),
            "multiple" => Ok(Self::Multiple),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GbP11DItemsListDeclarationsResponseItemsItemItemPaymentPayment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DomesticBills => write!(f, "domestic bills"),
            Self::AccountancyFees => write!(f, "accountancy fees"),
            Self::PrivateEducation => write!(f, "private education"),
            Self::PrivateCarExpenses => write!(f, "private car expenses"),
            Self::SeasonTickets => write!(f, "season tickets"),
            Self::Other => write!(f, "other"),
            Self::Multiple => write!(f, "multiple"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
