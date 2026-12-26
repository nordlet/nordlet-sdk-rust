pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FeedbackSubmitAccountRequestCategory {
    Bug,
    Feature,
    Friction,
    General,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for FeedbackSubmitAccountRequestCategory {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Bug => serializer.serialize_str("bug"),
            Self::Feature => serializer.serialize_str("feature"),
            Self::Friction => serializer.serialize_str("friction"),
            Self::General => serializer.serialize_str("general"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for FeedbackSubmitAccountRequestCategory {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "bug" => Ok(Self::Bug),
            "feature" => Ok(Self::Feature),
            "friction" => Ok(Self::Friction),
            "general" => Ok(Self::General),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for FeedbackSubmitAccountRequestCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bug => write!(f, "bug"),
            Self::Feature => write!(f, "feature"),
            Self::Friction => write!(f, "friction"),
            Self::General => write!(f, "general"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
