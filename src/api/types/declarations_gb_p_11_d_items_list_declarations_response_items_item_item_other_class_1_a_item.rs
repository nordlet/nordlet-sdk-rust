pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GbP11DItemsListDeclarationsResponseItemsItemItemOtherClass1AItem {
    SubscriptionsAndFees,
    EducationalAssistanceCl1A,
    NonQualifyingRelocationBen,
    StopLossCharges,
    Other,
    Multiple,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GbP11DItemsListDeclarationsResponseItemsItemItemOtherClass1AItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SubscriptionsAndFees => serializer.serialize_str("subscriptions and fees"),
            Self::EducationalAssistanceCl1A => {
                serializer.serialize_str("educational assistance CL1A")
            }
            Self::NonQualifyingRelocationBen => {
                serializer.serialize_str("non-qualifying relocation ben")
            }
            Self::StopLossCharges => serializer.serialize_str("stop loss charges"),
            Self::Other => serializer.serialize_str("other"),
            Self::Multiple => serializer.serialize_str("multiple"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GbP11DItemsListDeclarationsResponseItemsItemItemOtherClass1AItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "subscriptions and fees" => Ok(Self::SubscriptionsAndFees),
            "educational assistance CL1A" => Ok(Self::EducationalAssistanceCl1A),
            "non-qualifying relocation ben" => Ok(Self::NonQualifyingRelocationBen),
            "stop loss charges" => Ok(Self::StopLossCharges),
            "other" => Ok(Self::Other),
            "multiple" => Ok(Self::Multiple),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GbP11DItemsListDeclarationsResponseItemsItemItemOtherClass1AItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SubscriptionsAndFees => write!(f, "subscriptions and fees"),
            Self::EducationalAssistanceCl1A => write!(f, "educational assistance CL1A"),
            Self::NonQualifyingRelocationBen => write!(f, "non-qualifying relocation ben"),
            Self::StopLossCharges => write!(f, "stop loss charges"),
            Self::Other => write!(f, "other"),
            Self::Multiple => write!(f, "multiple"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
