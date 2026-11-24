pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum JournalTemplatesListLedgerResponseRowsItemLinesItemSide {
    Debit,
    Credit,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for JournalTemplatesListLedgerResponseRowsItemLinesItemSide {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Debit => serializer.serialize_str("debit"),
            Self::Credit => serializer.serialize_str("credit"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for JournalTemplatesListLedgerResponseRowsItemLinesItemSide {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "debit" => Ok(Self::Debit),
            "credit" => Ok(Self::Credit),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for JournalTemplatesListLedgerResponseRowsItemLinesItemSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Debit => write!(f, "debit"),
            Self::Credit => write!(f, "credit"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
