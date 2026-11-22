pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsDeUnemploymentGetDeclarationsResponseUc8A {
    #[serde(default)]
    pub pages: Vec<UsDeUnemploymentGetDeclarationsResponseUc8APagesItem>,
    #[serde(default)]
    pub line32: String,
    #[serde(default)]
    pub line33: String,
}

impl UsDeUnemploymentGetDeclarationsResponseUc8A {
    pub fn builder() -> UsDeUnemploymentGetDeclarationsResponseUc8ABuilder {
        <UsDeUnemploymentGetDeclarationsResponseUc8ABuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsDeUnemploymentGetDeclarationsResponseUc8ABuilder {
    pages: Option<Vec<UsDeUnemploymentGetDeclarationsResponseUc8APagesItem>>,
    line32: Option<String>,
    line33: Option<String>,
}

impl UsDeUnemploymentGetDeclarationsResponseUc8ABuilder {
    pub fn pages(
        mut self,
        value: Vec<UsDeUnemploymentGetDeclarationsResponseUc8APagesItem>,
    ) -> Self {
        self.pages = Some(value);
        self
    }

    pub fn line32(mut self, value: impl Into<String>) -> Self {
        self.line32 = Some(value.into());
        self
    }

    pub fn line33(mut self, value: impl Into<String>) -> Self {
        self.line33 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UsDeUnemploymentGetDeclarationsResponseUc8A`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pages`](UsDeUnemploymentGetDeclarationsResponseUc8ABuilder::pages)
    /// - [`line32`](UsDeUnemploymentGetDeclarationsResponseUc8ABuilder::line32)
    /// - [`line33`](UsDeUnemploymentGetDeclarationsResponseUc8ABuilder::line33)
    pub fn build(self) -> Result<UsDeUnemploymentGetDeclarationsResponseUc8A, BuildError> {
        Ok(UsDeUnemploymentGetDeclarationsResponseUc8A {
            pages: self
                .pages
                .ok_or_else(|| BuildError::missing_field("pages"))?,
            line32: self
                .line32
                .ok_or_else(|| BuildError::missing_field("line32"))?,
            line33: self
                .line33
                .ok_or_else(|| BuildError::missing_field("line33"))?,
        })
    }
}
