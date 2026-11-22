pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UsSalesTaxGetDeclarationsRequest {
    #[serde(default)]
    pub from: NaiveDate,
    #[serde(default)]
    pub to: NaiveDate,
}

impl UsSalesTaxGetDeclarationsRequest {
    pub fn builder() -> UsSalesTaxGetDeclarationsRequestBuilder {
        <UsSalesTaxGetDeclarationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsSalesTaxGetDeclarationsRequestBuilder {
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
}

impl UsSalesTaxGetDeclarationsRequestBuilder {
    pub fn from(mut self, value: NaiveDate) -> Self {
        self.from = Some(value);
        self
    }

    pub fn to(mut self, value: NaiveDate) -> Self {
        self.to = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsSalesTaxGetDeclarationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from`](UsSalesTaxGetDeclarationsRequestBuilder::from)
    /// - [`to`](UsSalesTaxGetDeclarationsRequestBuilder::to)
    pub fn build(self) -> Result<UsSalesTaxGetDeclarationsRequest, BuildError> {
        Ok(UsSalesTaxGetDeclarationsRequest {
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
        })
    }
}
