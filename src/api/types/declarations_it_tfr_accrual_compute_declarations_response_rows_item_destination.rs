pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ItTfrAccrualComputeDeclarationsResponseRowsItemDestination {
    Azienda,
    FondoTesoreria,
    PrevidenzaComplementare,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ItTfrAccrualComputeDeclarationsResponseRowsItemDestination {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Azienda => serializer.serialize_str("azienda"),
            Self::FondoTesoreria => serializer.serialize_str("fondo-tesoreria"),
            Self::PrevidenzaComplementare => serializer.serialize_str("previdenza-complementare"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ItTfrAccrualComputeDeclarationsResponseRowsItemDestination {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "azienda" => Ok(Self::Azienda),
            "fondo-tesoreria" => Ok(Self::FondoTesoreria),
            "previdenza-complementare" => Ok(Self::PrevidenzaComplementare),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ItTfrAccrualComputeDeclarationsResponseRowsItemDestination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Azienda => write!(f, "azienda"),
            Self::FondoTesoreria => write!(f, "fondo-tesoreria"),
            Self::PrevidenzaComplementare => write!(f, "previdenza-complementare"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
