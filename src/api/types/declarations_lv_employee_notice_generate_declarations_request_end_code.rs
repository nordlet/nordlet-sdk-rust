pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LvEmployeeNoticeGenerateDeclarationsRequestEndCode {
    TwentyOne,
    TwentyTwo,
    TwentyThree,
    TwentyFour,
    TwentyFive,
    TwentySix,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LvEmployeeNoticeGenerateDeclarationsRequestEndCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::TwentyOne => serializer.serialize_str("21"),
            Self::TwentyTwo => serializer.serialize_str("22"),
            Self::TwentyThree => serializer.serialize_str("23"),
            Self::TwentyFour => serializer.serialize_str("24"),
            Self::TwentyFive => serializer.serialize_str("25"),
            Self::TwentySix => serializer.serialize_str("26"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LvEmployeeNoticeGenerateDeclarationsRequestEndCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "21" => Ok(Self::TwentyOne),
            "22" => Ok(Self::TwentyTwo),
            "23" => Ok(Self::TwentyThree),
            "24" => Ok(Self::TwentyFour),
            "25" => Ok(Self::TwentyFive),
            "26" => Ok(Self::TwentySix),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LvEmployeeNoticeGenerateDeclarationsRequestEndCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TwentyOne => write!(f, "21"),
            Self::TwentyTwo => write!(f, "22"),
            Self::TwentyThree => write!(f, "23"),
            Self::TwentyFour => write!(f, "24"),
            Self::TwentyFive => write!(f, "25"),
            Self::TwentySix => write!(f, "26"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
