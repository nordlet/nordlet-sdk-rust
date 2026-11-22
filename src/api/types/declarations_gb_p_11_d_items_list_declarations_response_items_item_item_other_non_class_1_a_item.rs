pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GbP11DItemsListDeclarationsResponseItemsItemItemOtherNonClass1AItem {
    SubsAndProfessionalFees,
    NurseryPlaces,
    EducationalAssistance,
    LoansWrittenOrWaived,
    Multiple,
    Other,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GbP11DItemsListDeclarationsResponseItemsItemItemOtherNonClass1AItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SubsAndProfessionalFees => serializer.serialize_str("subs and professional fees"),
            Self::NurseryPlaces => serializer.serialize_str("nursery places"),
            Self::EducationalAssistance => serializer.serialize_str("educational assistance"),
            Self::LoansWrittenOrWaived => serializer.serialize_str("loans written or waived"),
            Self::Multiple => serializer.serialize_str("multiple"),
            Self::Other => serializer.serialize_str("other"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GbP11DItemsListDeclarationsResponseItemsItemItemOtherNonClass1AItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "subs and professional fees" => Ok(Self::SubsAndProfessionalFees),
            "nursery places" => Ok(Self::NurseryPlaces),
            "educational assistance" => Ok(Self::EducationalAssistance),
            "loans written or waived" => Ok(Self::LoansWrittenOrWaived),
            "multiple" => Ok(Self::Multiple),
            "other" => Ok(Self::Other),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GbP11DItemsListDeclarationsResponseItemsItemItemOtherNonClass1AItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SubsAndProfessionalFees => write!(f, "subs and professional fees"),
            Self::NurseryPlaces => write!(f, "nursery places"),
            Self::EducationalAssistance => write!(f, "educational assistance"),
            Self::LoansWrittenOrWaived => write!(f, "loans written or waived"),
            Self::Multiple => write!(f, "multiple"),
            Self::Other => write!(f, "other"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
