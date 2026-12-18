pub use crate::prelude::*;

/// The order or contract an advance invoice is paid for: each line with the name of the goods or services, its net value and VAT, and the VAT type or rate, in the currency of the advance invoice. The Polish KSeF FA(3) file of an advance invoice writes it as the Zamowienie element (VAT Act art. 106f ust. 1 pkt 4). Only on an advance invoice (422).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesLockSalesResponseAdvanceOrder {
    #[serde(default)]
    pub lines: Vec<InvoicesLockSalesResponseAdvanceOrderLinesItem>,
}

impl InvoicesLockSalesResponseAdvanceOrder {
    pub fn builder() -> InvoicesLockSalesResponseAdvanceOrderBuilder {
        <InvoicesLockSalesResponseAdvanceOrderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesLockSalesResponseAdvanceOrderBuilder {
    lines: Option<Vec<InvoicesLockSalesResponseAdvanceOrderLinesItem>>,
}

impl InvoicesLockSalesResponseAdvanceOrderBuilder {
    pub fn lines(mut self, value: Vec<InvoicesLockSalesResponseAdvanceOrderLinesItem>) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesLockSalesResponseAdvanceOrder`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lines`](InvoicesLockSalesResponseAdvanceOrderBuilder::lines)
    pub fn build(self) -> Result<InvoicesLockSalesResponseAdvanceOrder, BuildError> {
        Ok(InvoicesLockSalesResponseAdvanceOrder {
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
        })
    }
}
