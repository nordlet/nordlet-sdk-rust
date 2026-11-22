pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsDeUnemploymentGetDeclarationsResponseUc8APagesItem {
    #[serde(default)]
    pub rows: Vec<UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItem>,
    #[serde(default)]
    pub line31: String,
}

impl UsDeUnemploymentGetDeclarationsResponseUc8APagesItem {
    pub fn builder() -> UsDeUnemploymentGetDeclarationsResponseUc8APagesItemBuilder {
        <UsDeUnemploymentGetDeclarationsResponseUc8APagesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsDeUnemploymentGetDeclarationsResponseUc8APagesItemBuilder {
    rows: Option<Vec<UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItem>>,
    line31: Option<String>,
}

impl UsDeUnemploymentGetDeclarationsResponseUc8APagesItemBuilder {
    pub fn rows(
        mut self,
        value: Vec<UsDeUnemploymentGetDeclarationsResponseUc8APagesItemRowsItem>,
    ) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn line31(mut self, value: impl Into<String>) -> Self {
        self.line31 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsDeUnemploymentGetDeclarationsResponseUc8APagesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rows`](UsDeUnemploymentGetDeclarationsResponseUc8APagesItemBuilder::rows)
    /// - [`line31`](UsDeUnemploymentGetDeclarationsResponseUc8APagesItemBuilder::line31)
    pub fn build(self) -> Result<UsDeUnemploymentGetDeclarationsResponseUc8APagesItem, BuildError> {
        Ok(UsDeUnemploymentGetDeclarationsResponseUc8APagesItem {
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
            line31: self
                .line31
                .ok_or_else(|| BuildError::missing_field("line31"))?,
        })
    }
}
