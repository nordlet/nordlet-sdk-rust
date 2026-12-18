pub use crate::prelude::*;

/// The order or contract an advance invoice is paid for: each line with the name of the goods or services, its net value and VAT, and the VAT type or rate, in the currency of the advance invoice. The Polish KSeF FA(3) file of an advance invoice writes it as the Zamowienie element (VAT Act art. 106f ust. 1 pkt 4). Only on an advance invoice (422).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoicesListSalesResponseRowsItemAdvanceOrder {
    #[serde(default)]
    pub lines: Vec<InvoicesListSalesResponseRowsItemAdvanceOrderLinesItem>,
}

impl InvoicesListSalesResponseRowsItemAdvanceOrder {
    pub fn builder() -> InvoicesListSalesResponseRowsItemAdvanceOrderBuilder {
        <InvoicesListSalesResponseRowsItemAdvanceOrderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoicesListSalesResponseRowsItemAdvanceOrderBuilder {
    lines: Option<Vec<InvoicesListSalesResponseRowsItemAdvanceOrderLinesItem>>,
}

impl InvoicesListSalesResponseRowsItemAdvanceOrderBuilder {
    pub fn lines(
        mut self,
        value: Vec<InvoicesListSalesResponseRowsItemAdvanceOrderLinesItem>,
    ) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoicesListSalesResponseRowsItemAdvanceOrder`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lines`](InvoicesListSalesResponseRowsItemAdvanceOrderBuilder::lines)
    pub fn build(self) -> Result<InvoicesListSalesResponseRowsItemAdvanceOrder, BuildError> {
        Ok(InvoicesListSalesResponseRowsItemAdvanceOrder {
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
        })
    }
}
