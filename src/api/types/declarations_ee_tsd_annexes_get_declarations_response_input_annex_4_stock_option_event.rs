pub use crate::prelude::*;

/// `sale`: the option was sold (4081 – 4083); `exercise`: the shares were acquired (4081 – 4082 – 4083)
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionEvent {
    Sale,
    Exercise,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Sale => serializer.serialize_str("sale"),
            Self::Exercise => serializer.serialize_str("exercise"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "sale" => Ok(Self::Sale),
            "exercise" => Ok(Self::Exercise),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EeTsdAnnexesGetDeclarationsResponseInputAnnex4StockOptionEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sale => write!(f, "sale"),
            Self::Exercise => write!(f, "exercise"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
