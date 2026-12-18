pub use crate::prelude::*;

/// The order or contract an advance invoice is paid for: each line with the name of the goods or services, its net value and VAT, and the VAT type or rate, in the currency of the advance invoice. The Polish KSeF FA(3) file of an advance invoice writes it as the Zamowienie element (VAT Act art. 106f ust. 1 pkt 4). Only on an advance invoice (422).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesReverseSalesResponseAdvanceOrder {
    #[serde(default)]
    pub lines: Vec<InvoicesReverseSalesResponseAdvanceOrderLinesItem>,
}

impl InvoicesReverseSalesResponseAdvanceOrder {
    pub fn builder() -> InvoicesReverseSalesResponseAdvanceOrderBuilder {
        <InvoicesReverseSalesResponseAdvanceOrderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesReverseSalesResponseAdvanceOrderBuilder {
    lines: Option<Vec<InvoicesReverseSalesResponseAdvanceOrderLinesItem>>,
}

impl InvoicesReverseSalesResponseAdvanceOrderBuilder {
    pub fn lines(mut self, value: Vec<InvoicesReverseSalesResponseAdvanceOrderLinesItem>) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesReverseSalesResponseAdvanceOrder`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lines`](InvoicesReverseSalesResponseAdvanceOrderBuilder::lines)
    pub fn build(self) -> Result<InvoicesReverseSalesResponseAdvanceOrder, BuildError> {
        Ok(InvoicesReverseSalesResponseAdvanceOrder {
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
        })
    }
}
