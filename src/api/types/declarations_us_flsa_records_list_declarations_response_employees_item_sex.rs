pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UsFlsaRecordsListDeclarationsResponseEmployeesItemSex {
    M,
    F,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UsFlsaRecordsListDeclarationsResponseEmployeesItemSex {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::M => serializer.serialize_str("M"),
            Self::F => serializer.serialize_str("F"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UsFlsaRecordsListDeclarationsResponseEmployeesItemSex {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "M" => Ok(Self::M),
            "F" => Ok(Self::F),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UsFlsaRecordsListDeclarationsResponseEmployeesItemSex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::M => write!(f, "M"),
            Self::F => write!(f, "F"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
