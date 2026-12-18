pub use crate::prelude::*;

/// The order or contract an advance invoice is paid for: each line with the name of the goods or services, its net value and VAT, and the VAT type or rate, in the currency of the advance invoice. The Polish KSeF FA(3) file of an advance invoice writes it as the Zamowienie element (VAT Act art. 106f ust. 1 pkt 4). Only on an advance invoice (422).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesUnlockSalesResponseAdvanceOrder {
    #[serde(default)]
    pub lines: Vec<InvoicesUnlockSalesResponseAdvanceOrderLinesItem>,
}

impl InvoicesUnlockSalesResponseAdvanceOrder {
    pub fn builder() -> InvoicesUnlockSalesResponseAdvanceOrderBuilder {
        <InvoicesUnlockSalesResponseAdvanceOrderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesUnlockSalesResponseAdvanceOrderBuilder {
    lines: Option<Vec<InvoicesUnlockSalesResponseAdvanceOrderLinesItem>>,
}

impl InvoicesUnlockSalesResponseAdvanceOrderBuilder {
    pub fn lines(mut self, value: Vec<InvoicesUnlockSalesResponseAdvanceOrderLinesItem>) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesUnlockSalesResponseAdvanceOrder`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lines`](InvoicesUnlockSalesResponseAdvanceOrderBuilder::lines)
    pub fn build(self) -> Result<InvoicesUnlockSalesResponseAdvanceOrder, BuildError> {
        Ok(InvoicesUnlockSalesResponseAdvanceOrder {
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
        })
    }
}
