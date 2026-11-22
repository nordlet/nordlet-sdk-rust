pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItem {
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub line: f64,
    #[serde(rename = "socialSecurityNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_security_number: Option<String>,
    #[serde(rename = "firstInitial")]
    #[serde(default)]
    pub first_initial: String,
    #[serde(rename = "middleInitial")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub middle_initial: Option<String>,
    #[serde(rename = "lastName")]
    #[serde(default)]
    pub last_name: String,
    #[serde(rename = "grossCoveredWages")]
    #[serde(default)]
    pub gross_covered_wages: String,
}

impl UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItem {
    pub fn builder() -> UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItemBuilder {
        <UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItemBuilder {
    line: Option<f64>,
    social_security_number: Option<String>,
    first_initial: Option<String>,
    middle_initial: Option<String>,
    last_name: Option<String>,
    gross_covered_wages: Option<String>,
}

impl UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItemBuilder {
    pub fn line(mut self, value: f64) -> Self {
        self.line = Some(value);
        self
    }

    pub fn social_security_number(mut self, value: impl Into<String>) -> Self {
        self.social_security_number = Some(value.into());
        self
    }

    pub fn first_initial(mut self, value: impl Into<String>) -> Self {
        self.first_initial = Some(value.into());
        self
    }

    pub fn middle_initial(mut self, value: impl Into<String>) -> Self {
        self.middle_initial = Some(value.into());
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    pub fn gross_covered_wages(mut self, value: impl Into<String>) -> Self {
        self.gross_covered_wages = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`line`](UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItemBuilder::line)
    /// - [`first_initial`](UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItemBuilder::first_initial)
    /// - [`last_name`](UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItemBuilder::last_name)
    /// - [`gross_covered_wages`](UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItemBuilder::gross_covered_wages)
    pub fn build(
        self,
    ) -> Result<UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItem, BuildError> {
        Ok(
            UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItem {
                line: self.line.ok_or_else(|| BuildError::missing_field("line"))?,
                social_security_number: self.social_security_number,
                first_initial: self
                    .first_initial
                    .ok_or_else(|| BuildError::missing_field("first_initial"))?,
                middle_initial: self.middle_initial,
                last_name: self
                    .last_name
                    .ok_or_else(|| BuildError::missing_field("last_name"))?,
                gross_covered_wages: self
                    .gross_covered_wages
                    .ok_or_else(|| BuildError::missing_field("gross_covered_wages"))?,
            },
        )
    }
}
