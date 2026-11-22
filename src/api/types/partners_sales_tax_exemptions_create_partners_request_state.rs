pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SalesTaxExemptionsCreatePartnersRequestState {
    UsAr,
    UsGa,
    UsIa,
    UsIn,
    UsKs,
    UsKy,
    UsMi,
    UsMn,
    UsNc,
    UsNd,
    UsNe,
    UsNj,
    UsNv,
    UsOh,
    UsOk,
    UsRi,
    UsSd,
    UsTn,
    UsUt,
    UsVt,
    UsWa,
    UsWi,
    UsWv,
    UsWy,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SalesTaxExemptionsCreatePartnersRequestState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::UsAr => serializer.serialize_str("US-AR"),
            Self::UsGa => serializer.serialize_str("US-GA"),
            Self::UsIa => serializer.serialize_str("US-IA"),
            Self::UsIn => serializer.serialize_str("US-IN"),
            Self::UsKs => serializer.serialize_str("US-KS"),
            Self::UsKy => serializer.serialize_str("US-KY"),
            Self::UsMi => serializer.serialize_str("US-MI"),
            Self::UsMn => serializer.serialize_str("US-MN"),
            Self::UsNc => serializer.serialize_str("US-NC"),
            Self::UsNd => serializer.serialize_str("US-ND"),
            Self::UsNe => serializer.serialize_str("US-NE"),
            Self::UsNj => serializer.serialize_str("US-NJ"),
            Self::UsNv => serializer.serialize_str("US-NV"),
            Self::UsOh => serializer.serialize_str("US-OH"),
            Self::UsOk => serializer.serialize_str("US-OK"),
            Self::UsRi => serializer.serialize_str("US-RI"),
            Self::UsSd => serializer.serialize_str("US-SD"),
            Self::UsTn => serializer.serialize_str("US-TN"),
            Self::UsUt => serializer.serialize_str("US-UT"),
            Self::UsVt => serializer.serialize_str("US-VT"),
            Self::UsWa => serializer.serialize_str("US-WA"),
            Self::UsWi => serializer.serialize_str("US-WI"),
            Self::UsWv => serializer.serialize_str("US-WV"),
            Self::UsWy => serializer.serialize_str("US-WY"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SalesTaxExemptionsCreatePartnersRequestState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "US-AR" => Ok(Self::UsAr),
            "US-GA" => Ok(Self::UsGa),
            "US-IA" => Ok(Self::UsIa),
            "US-IN" => Ok(Self::UsIn),
            "US-KS" => Ok(Self::UsKs),
            "US-KY" => Ok(Self::UsKy),
            "US-MI" => Ok(Self::UsMi),
            "US-MN" => Ok(Self::UsMn),
            "US-NC" => Ok(Self::UsNc),
            "US-ND" => Ok(Self::UsNd),
            "US-NE" => Ok(Self::UsNe),
            "US-NJ" => Ok(Self::UsNj),
            "US-NV" => Ok(Self::UsNv),
            "US-OH" => Ok(Self::UsOh),
            "US-OK" => Ok(Self::UsOk),
            "US-RI" => Ok(Self::UsRi),
            "US-SD" => Ok(Self::UsSd),
            "US-TN" => Ok(Self::UsTn),
            "US-UT" => Ok(Self::UsUt),
            "US-VT" => Ok(Self::UsVt),
            "US-WA" => Ok(Self::UsWa),
            "US-WI" => Ok(Self::UsWi),
            "US-WV" => Ok(Self::UsWv),
            "US-WY" => Ok(Self::UsWy),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SalesTaxExemptionsCreatePartnersRequestState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UsAr => write!(f, "US-AR"),
            Self::UsGa => write!(f, "US-GA"),
            Self::UsIa => write!(f, "US-IA"),
            Self::UsIn => write!(f, "US-IN"),
            Self::UsKs => write!(f, "US-KS"),
            Self::UsKy => write!(f, "US-KY"),
            Self::UsMi => write!(f, "US-MI"),
            Self::UsMn => write!(f, "US-MN"),
            Self::UsNc => write!(f, "US-NC"),
            Self::UsNd => write!(f, "US-ND"),
            Self::UsNe => write!(f, "US-NE"),
            Self::UsNj => write!(f, "US-NJ"),
            Self::UsNv => write!(f, "US-NV"),
            Self::UsOh => write!(f, "US-OH"),
            Self::UsOk => write!(f, "US-OK"),
            Self::UsRi => write!(f, "US-RI"),
            Self::UsSd => write!(f, "US-SD"),
            Self::UsTn => write!(f, "US-TN"),
            Self::UsUt => write!(f, "US-UT"),
            Self::UsVt => write!(f, "US-VT"),
            Self::UsWa => write!(f, "US-WA"),
            Self::UsWi => write!(f, "US-WI"),
            Self::UsWv => write!(f, "US-WV"),
            Self::UsWy => write!(f, "US-WY"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
