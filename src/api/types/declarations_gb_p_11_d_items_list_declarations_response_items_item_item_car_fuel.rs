pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel {
    F,
    D,
    A,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::F => serializer.serialize_str("F"),
            Self::D => serializer.serialize_str("D"),
            Self::A => serializer.serialize_str("A"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "F" => Ok(Self::F),
            "D" => Ok(Self::D),
            "A" => Ok(Self::A),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GbP11DItemsListDeclarationsResponseItemsItemItemCarFuel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::F => write!(f, "F"),
            Self::D => write!(f, "D"),
            Self::A => write!(f, "A"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
