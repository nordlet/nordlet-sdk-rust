pub use crate::prelude::*;

/// 6240: 621 transfer price, 6211 transfer price with a party under TuMS § 52¹, 622 income not received or cost not incurred, 623 hybrid mismatch (TuMS §§ 54⁷, 54⁸), 624 market value on a transfer to a tonnage unit
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemTypeCode {
    SixHundredTwentyOne,
    SixHundredTwentyTwo,
    SixHundredTwentyThree,
    SixHundredTwentyFour,
    SixThousandTwoHundredEleven,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemTypeCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SixHundredTwentyOne => serializer.serialize_str("621"),
            Self::SixHundredTwentyTwo => serializer.serialize_str("622"),
            Self::SixHundredTwentyThree => serializer.serialize_str("623"),
            Self::SixHundredTwentyFour => serializer.serialize_str("624"),
            Self::SixThousandTwoHundredEleven => serializer.serialize_str("6211"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de>
    for EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemTypeCode
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "621" => Ok(Self::SixHundredTwentyOne),
            "622" => Ok(Self::SixHundredTwentyTwo),
            "623" => Ok(Self::SixHundredTwentyThree),
            "624" => Ok(Self::SixHundredTwentyFour),
            "6211" => Ok(Self::SixThousandTwoHundredEleven),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EeTsdAnnexesSetDeclarationsResponseInputAnnex6RelatedPartiesItemTypeCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SixHundredTwentyOne => write!(f, "621"),
            Self::SixHundredTwentyTwo => write!(f, "622"),
            Self::SixHundredTwentyThree => write!(f, "623"),
            Self::SixHundredTwentyFour => write!(f, "624"),
            Self::SixThousandTwoHundredEleven => write!(f, "6211"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
