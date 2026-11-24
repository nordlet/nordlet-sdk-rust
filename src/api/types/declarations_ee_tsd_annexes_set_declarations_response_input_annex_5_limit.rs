pub use crate::prelude::*;

/// TuMS § 49 lg 2 limit used this month for 5020: `socialTax` 3 % of the personalised social-taxed payments of the year (5030), `profit` 10 % of the last financial year’s profit (5040, 5050); the choice of December is final
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EeTsdAnnexesSetDeclarationsResponseInputAnnex5Limit {
    SocialTax,
    Profit,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EeTsdAnnexesSetDeclarationsResponseInputAnnex5Limit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SocialTax => serializer.serialize_str("socialTax"),
            Self::Profit => serializer.serialize_str("profit"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EeTsdAnnexesSetDeclarationsResponseInputAnnex5Limit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "socialTax" => Ok(Self::SocialTax),
            "profit" => Ok(Self::Profit),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EeTsdAnnexesSetDeclarationsResponseInputAnnex5Limit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SocialTax => write!(f, "socialTax"),
            Self::Profit => write!(f, "profit"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
