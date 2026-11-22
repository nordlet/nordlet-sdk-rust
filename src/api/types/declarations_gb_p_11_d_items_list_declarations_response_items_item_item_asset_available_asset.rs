pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GbP11DItemsListDeclarationsResponseItemsItemItemAssetAvailableAsset {
    HolidayAccommodation,
    TimeshareAccommodation,
    Aircraft,
    Boat,
    CorporateHospitality,
    Multiple,
    Other,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GbP11DItemsListDeclarationsResponseItemsItemItemAssetAvailableAsset {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::HolidayAccommodation => serializer.serialize_str("holiday accommodation"),
            Self::TimeshareAccommodation => serializer.serialize_str("timeshare accommodation"),
            Self::Aircraft => serializer.serialize_str("aircraft"),
            Self::Boat => serializer.serialize_str("boat"),
            Self::CorporateHospitality => serializer.serialize_str("corporate hospitality"),
            Self::Multiple => serializer.serialize_str("multiple"),
            Self::Other => serializer.serialize_str("other"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GbP11DItemsListDeclarationsResponseItemsItemItemAssetAvailableAsset {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "holiday accommodation" => Ok(Self::HolidayAccommodation),
            "timeshare accommodation" => Ok(Self::TimeshareAccommodation),
            "aircraft" => Ok(Self::Aircraft),
            "boat" => Ok(Self::Boat),
            "corporate hospitality" => Ok(Self::CorporateHospitality),
            "multiple" => Ok(Self::Multiple),
            "other" => Ok(Self::Other),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GbP11DItemsListDeclarationsResponseItemsItemItemAssetAvailableAsset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HolidayAccommodation => write!(f, "holiday accommodation"),
            Self::TimeshareAccommodation => write!(f, "timeshare accommodation"),
            Self::Aircraft => write!(f, "aircraft"),
            Self::Boat => write!(f, "boat"),
            Self::CorporateHospitality => write!(f, "corporate hospitality"),
            Self::Multiple => write!(f, "multiple"),
            Self::Other => write!(f, "other"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
