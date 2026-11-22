pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SalesTaxExemptionsCreatePartnersRequestBusinessType {
    Ten,
    Eleven,
    Twelve,
    Thirteen,
    Fourteen,
    Fifteen,
    Sixteen,
    Seventeen,
    Eighteen,
    Nineteen,
    Twenty,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SalesTaxExemptionsCreatePartnersRequestBusinessType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Ten => serializer.serialize_str("10"),
            Self::Eleven => serializer.serialize_str("11"),
            Self::Twelve => serializer.serialize_str("12"),
            Self::Thirteen => serializer.serialize_str("13"),
            Self::Fourteen => serializer.serialize_str("14"),
            Self::Fifteen => serializer.serialize_str("15"),
            Self::Sixteen => serializer.serialize_str("16"),
            Self::Seventeen => serializer.serialize_str("17"),
            Self::Eighteen => serializer.serialize_str("18"),
            Self::Nineteen => serializer.serialize_str("19"),
            Self::Twenty => serializer.serialize_str("20"),
            Self::One => serializer.serialize_str("01"),
            Self::Two => serializer.serialize_str("02"),
            Self::Three => serializer.serialize_str("03"),
            Self::Four => serializer.serialize_str("04"),
            Self::Five => serializer.serialize_str("05"),
            Self::Six => serializer.serialize_str("06"),
            Self::Seven => serializer.serialize_str("07"),
            Self::Eight => serializer.serialize_str("08"),
            Self::Nine => serializer.serialize_str("09"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SalesTaxExemptionsCreatePartnersRequestBusinessType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "10" => Ok(Self::Ten),
            "11" => Ok(Self::Eleven),
            "12" => Ok(Self::Twelve),
            "13" => Ok(Self::Thirteen),
            "14" => Ok(Self::Fourteen),
            "15" => Ok(Self::Fifteen),
            "16" => Ok(Self::Sixteen),
            "17" => Ok(Self::Seventeen),
            "18" => Ok(Self::Eighteen),
            "19" => Ok(Self::Nineteen),
            "20" => Ok(Self::Twenty),
            "01" => Ok(Self::One),
            "02" => Ok(Self::Two),
            "03" => Ok(Self::Three),
            "04" => Ok(Self::Four),
            "05" => Ok(Self::Five),
            "06" => Ok(Self::Six),
            "07" => Ok(Self::Seven),
            "08" => Ok(Self::Eight),
            "09" => Ok(Self::Nine),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SalesTaxExemptionsCreatePartnersRequestBusinessType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ten => write!(f, "10"),
            Self::Eleven => write!(f, "11"),
            Self::Twelve => write!(f, "12"),
            Self::Thirteen => write!(f, "13"),
            Self::Fourteen => write!(f, "14"),
            Self::Fifteen => write!(f, "15"),
            Self::Sixteen => write!(f, "16"),
            Self::Seventeen => write!(f, "17"),
            Self::Eighteen => write!(f, "18"),
            Self::Nineteen => write!(f, "19"),
            Self::Twenty => write!(f, "20"),
            Self::One => write!(f, "01"),
            Self::Two => write!(f, "02"),
            Self::Three => write!(f, "03"),
            Self::Four => write!(f, "04"),
            Self::Five => write!(f, "05"),
            Self::Six => write!(f, "06"),
            Self::Seven => write!(f, "07"),
            Self::Eight => write!(f, "08"),
            Self::Nine => write!(f, "09"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
