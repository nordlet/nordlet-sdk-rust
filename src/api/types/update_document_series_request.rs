pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateDocumentSeriesRequest {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "documentType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_type: Option<UpdateDocumentSeriesRequestDocumentType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(rename = "operationTypeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_type_id: Option<String>,
    #[serde(rename = "numberLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_length: Option<i64>,
    #[serde(rename = "nextNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_number: Option<i64>,
    #[serde(rename = "allocatedFrom")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allocated_from: Option<i64>,
    #[serde(rename = "allocatedTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allocated_to: Option<i64>,
    #[serde(rename = "warehouseId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warehouse_id: Option<String>,
    #[serde(rename = "printSeries")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print_series: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    #[serde(rename = "isDefault")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
    #[serde(rename = "isActive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

impl UpdateDocumentSeriesRequest {
    pub fn builder() -> UpdateDocumentSeriesRequestBuilder {
        <UpdateDocumentSeriesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateDocumentSeriesRequestBuilder {
    id: Option<String>,
    document_type: Option<UpdateDocumentSeriesRequestDocumentType>,
    prefix: Option<String>,
    name: Option<String>,
    label: Option<String>,
    operation_type_id: Option<String>,
    number_length: Option<i64>,
    next_number: Option<i64>,
    allocated_from: Option<i64>,
    allocated_to: Option<i64>,
    warehouse_id: Option<String>,
    print_series: Option<bool>,
    suffix: Option<String>,
    is_default: Option<bool>,
    is_active: Option<bool>,
}

impl UpdateDocumentSeriesRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn document_type(mut self, value: UpdateDocumentSeriesRequestDocumentType) -> Self {
        self.document_type = Some(value);
        self
    }

    pub fn prefix(mut self, value: impl Into<String>) -> Self {
        self.prefix = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn operation_type_id(mut self, value: impl Into<String>) -> Self {
        self.operation_type_id = Some(value.into());
        self
    }

    pub fn number_length(mut self, value: i64) -> Self {
        self.number_length = Some(value);
        self
    }

    pub fn next_number(mut self, value: i64) -> Self {
        self.next_number = Some(value);
        self
    }

    pub fn allocated_from(mut self, value: i64) -> Self {
        self.allocated_from = Some(value);
        self
    }

    pub fn allocated_to(mut self, value: i64) -> Self {
        self.allocated_to = Some(value);
        self
    }

    pub fn warehouse_id(mut self, value: impl Into<String>) -> Self {
        self.warehouse_id = Some(value.into());
        self
    }

    pub fn print_series(mut self, value: bool) -> Self {
        self.print_series = Some(value);
        self
    }

    pub fn suffix(mut self, value: impl Into<String>) -> Self {
        self.suffix = Some(value.into());
        self
    }

    pub fn is_default(mut self, value: bool) -> Self {
        self.is_default = Some(value);
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateDocumentSeriesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UpdateDocumentSeriesRequestBuilder::id)
    pub fn build(self) -> Result<UpdateDocumentSeriesRequest, BuildError> {
        Ok(UpdateDocumentSeriesRequest {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            document_type: self.document_type,
            prefix: self.prefix,
            name: self.name,
            label: self.label,
            operation_type_id: self.operation_type_id,
            number_length: self.number_length,
            next_number: self.next_number,
            allocated_from: self.allocated_from,
            allocated_to: self.allocated_to,
            warehouse_id: self.warehouse_id,
            print_series: self.print_series,
            suffix: self.suffix,
            is_default: self.is_default,
            is_active: self.is_active,
        })
    }
}
