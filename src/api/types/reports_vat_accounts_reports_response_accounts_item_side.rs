pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum VatAccountsReportsResponseAccountsItemSide {
    Payable,
    Receivable,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for VatAccountsReportsResponseAccountsItemSide {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Payable => serializer.serialize_str("payable"),
            Self::Receivable => serializer.serialize_str("receivable"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for VatAccountsReportsResponseAccountsItemSide {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "payable" => Ok(Self::Payable),
            "receivable" => Ok(Self::Receivable),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for VatAccountsReportsResponseAccountsItemSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Payable => write!(f, "payable"),
            Self::Receivable => write!(f, "receivable"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
