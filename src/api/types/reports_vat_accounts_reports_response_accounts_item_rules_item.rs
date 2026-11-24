pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum VatAccountsReportsResponseAccountsItemRulesItem {
    SalesVatPayable,
    SalesOssVatPayable,
    PurchasesVatReceivable,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for VatAccountsReportsResponseAccountsItemRulesItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SalesVatPayable => serializer.serialize_str("sales.vatPayable"),
            Self::SalesOssVatPayable => serializer.serialize_str("sales.ossVatPayable"),
            Self::PurchasesVatReceivable => serializer.serialize_str("purchases.vatReceivable"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for VatAccountsReportsResponseAccountsItemRulesItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "sales.vatPayable" => Ok(Self::SalesVatPayable),
            "sales.ossVatPayable" => Ok(Self::SalesOssVatPayable),
            "purchases.vatReceivable" => Ok(Self::PurchasesVatReceivable),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for VatAccountsReportsResponseAccountsItemRulesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SalesVatPayable => write!(f, "sales.vatPayable"),
            Self::SalesOssVatPayable => write!(f, "sales.ossVatPayable"),
            Self::PurchasesVatReceivable => write!(f, "purchases.vatReceivable"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
