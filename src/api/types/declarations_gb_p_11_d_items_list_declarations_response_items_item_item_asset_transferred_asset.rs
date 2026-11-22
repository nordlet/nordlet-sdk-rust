pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GbP11DItemsListDeclarationsResponseItemsItemItemAssetTransferredAsset {
    Cars,
    Property,
    PreciousMetals,
    Other,
    Multiple,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GbP11DItemsListDeclarationsResponseItemsItemItemAssetTransferredAsset {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Cars => serializer.serialize_str("cars"),
            Self::Property => serializer.serialize_str("property"),
            Self::PreciousMetals => serializer.serialize_str("precious metals"),
            Self::Other => serializer.serialize_str("other"),
            Self::Multiple => serializer.serialize_str("multiple"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de>
    for GbP11DItemsListDeclarationsResponseItemsItemItemAssetTransferredAsset
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "cars" => Ok(Self::Cars),
            "property" => Ok(Self::Property),
            "precious metals" => Ok(Self::PreciousMetals),
            "other" => Ok(Self::Other),
            "multiple" => Ok(Self::Multiple),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GbP11DItemsListDeclarationsResponseItemsItemItemAssetTransferredAsset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cars => write!(f, "cars"),
            Self::Property => write!(f, "property"),
            Self::PreciousMetals => write!(f, "precious metals"),
            Self::Other => write!(f, "other"),
            Self::Multiple => write!(f, "multiple"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
