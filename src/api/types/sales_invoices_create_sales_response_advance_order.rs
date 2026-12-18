pub use crate::prelude::*;

/// The order or contract an advance invoice is paid for: each line with the name of the goods or services, its net value and VAT, and the VAT type or rate, in the currency of the advance invoice. The Polish KSeF FA(3) file of an advance invoice writes it as the Zamowienie element (VAT Act art. 106f ust. 1 pkt 4). Only on an advance invoice (422).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesCreateSalesResponseAdvanceOrder {
    #[serde(default)]
    pub lines: Vec<InvoicesCreateSalesResponseAdvanceOrderLinesItem>,
}

impl InvoicesCreateSalesResponseAdvanceOrder {
    pub fn builder() -> InvoicesCreateSalesResponseAdvanceOrderBuilder {
        <InvoicesCreateSalesResponseAdvanceOrderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesCreateSalesResponseAdvanceOrderBuilder {
    lines: Option<Vec<InvoicesCreateSalesResponseAdvanceOrderLinesItem>>,
}

impl InvoicesCreateSalesResponseAdvanceOrderBuilder {
    pub fn lines(mut self, value: Vec<InvoicesCreateSalesResponseAdvanceOrderLinesItem>) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesCreateSalesResponseAdvanceOrder`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lines`](InvoicesCreateSalesResponseAdvanceOrderBuilder::lines)
    pub fn build(self) -> Result<InvoicesCreateSalesResponseAdvanceOrder, BuildError> {
        Ok(InvoicesCreateSalesResponseAdvanceOrder {
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
        })
    }
}
