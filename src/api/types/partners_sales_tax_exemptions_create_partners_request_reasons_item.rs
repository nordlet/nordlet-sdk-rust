pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SalesTaxExemptionsCreatePartnersRequestReasonsItem {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SalesTaxExemptionsCreatePartnersRequestReasonsItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::A => serializer.serialize_str("A"),
            Self::B => serializer.serialize_str("B"),
            Self::C => serializer.serialize_str("C"),
            Self::D => serializer.serialize_str("D"),
            Self::E => serializer.serialize_str("E"),
            Self::F => serializer.serialize_str("F"),
            Self::G => serializer.serialize_str("G"),
            Self::H => serializer.serialize_str("H"),
            Self::I => serializer.serialize_str("I"),
            Self::J => serializer.serialize_str("J"),
            Self::K => serializer.serialize_str("K"),
            Self::L => serializer.serialize_str("L"),
            Self::M => serializer.serialize_str("M"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SalesTaxExemptionsCreatePartnersRequestReasonsItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "A" => Ok(Self::A),
            "B" => Ok(Self::B),
            "C" => Ok(Self::C),
            "D" => Ok(Self::D),
            "E" => Ok(Self::E),
            "F" => Ok(Self::F),
            "G" => Ok(Self::G),
            "H" => Ok(Self::H),
            "I" => Ok(Self::I),
            "J" => Ok(Self::J),
            "K" => Ok(Self::K),
            "L" => Ok(Self::L),
            "M" => Ok(Self::M),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SalesTaxExemptionsCreatePartnersRequestReasonsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::A => write!(f, "A"),
            Self::B => write!(f, "B"),
            Self::C => write!(f, "C"),
            Self::D => write!(f, "D"),
            Self::E => write!(f, "E"),
            Self::F => write!(f, "F"),
            Self::G => write!(f, "G"),
            Self::H => write!(f, "H"),
            Self::I => write!(f, "I"),
            Self::J => write!(f, "J"),
            Self::K => write!(f, "K"),
            Self::L => write!(f, "L"),
            Self::M => write!(f, "M"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
