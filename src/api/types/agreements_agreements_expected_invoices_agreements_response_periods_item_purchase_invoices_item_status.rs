pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemStatus {
    Draft,
    Registered,
    Reversed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize
    for AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemStatus
{
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Draft => serializer.serialize_str("draft"),
            Self::Registered => serializer.serialize_str("registered"),
            Self::Reversed => serializer.serialize_str("reversed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de>
    for AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemStatus
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "draft" => Ok(Self::Draft),
            "registered" => Ok(Self::Registered),
            "reversed" => Ok(Self::Reversed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display
    for AgreementsExpectedInvoicesAgreementsResponsePeriodsItemPurchaseInvoicesItemStatus
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Draft => write!(f, "draft"),
            Self::Registered => write!(f, "registered"),
            Self::Reversed => write!(f, "reversed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
