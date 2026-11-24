pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EuOssNonUnionComputeDeclarationsResponseRowsItemRateType {
    Standard,
    Reduced,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EuOssNonUnionComputeDeclarationsResponseRowsItemRateType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Standard => serializer.serialize_str("STANDARD"),
            Self::Reduced => serializer.serialize_str("REDUCED"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EuOssNonUnionComputeDeclarationsResponseRowsItemRateType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "STANDARD" => Ok(Self::Standard),
            "REDUCED" => Ok(Self::Reduced),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EuOssNonUnionComputeDeclarationsResponseRowsItemRateType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Standard => write!(f, "STANDARD"),
            Self::Reduced => write!(f, "REDUCED"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
