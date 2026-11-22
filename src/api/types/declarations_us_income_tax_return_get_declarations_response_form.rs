pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UsIncomeTaxReturnGetDeclarationsResponseForm {
    OneThousandSixtyFive,
    OneThousandOneHundredTwenty,
    OneThousandOneHundredTwentyS,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UsIncomeTaxReturnGetDeclarationsResponseForm {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::OneThousandSixtyFive => serializer.serialize_str("1065"),
            Self::OneThousandOneHundredTwenty => serializer.serialize_str("1120"),
            Self::OneThousandOneHundredTwentyS => serializer.serialize_str("1120-S"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UsIncomeTaxReturnGetDeclarationsResponseForm {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "1065" => Ok(Self::OneThousandSixtyFive),
            "1120" => Ok(Self::OneThousandOneHundredTwenty),
            "1120-S" => Ok(Self::OneThousandOneHundredTwentyS),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UsIncomeTaxReturnGetDeclarationsResponseForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OneThousandSixtyFive => write!(f, "1065"),
            Self::OneThousandOneHundredTwenty => write!(f, "1120"),
            Self::OneThousandOneHundredTwentyS => write!(f, "1120-S"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
