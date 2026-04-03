use serde::Deserialize;
use calamine::{RangeDeserializerBuilder, Reader, Xlsx, open_workbook};

#[derive(Debug, Deserialize)]
pub struct MessageRow {
    #[serde(rename = "Message Name")]
    pub message_name: Option<String>,
    #[serde(rename = "Field Def #")]
    pub field_def_number: Option<u32>,
    #[serde(rename = "Field Name")] 
    pub field_name: Option<String>,
    #[serde(rename = "Field Type")]
    pub field_type: Option<String>,
    pub array: Option<String>,
    pub components: Option<String>,
    pub scale: Option<u32>,
    pub offset: Option<i32>,
    pub units: Option<String>,
    pub bits: Option<String>,
    pub accumulate: Option<String>,
    #[serde(rename = "Ref Field Name")]
    pub ref_field_name: Option<String>,
    #[serde(rename = "Ref Field Vakue")]
    pub ref_field_value: Option<String>,
    pub comment: Option<String>,
    pub products: Option<String>,
    pub example: Option<String>
}

pub fn read_messages() -> Result<Vec<MessageRow>, Box<dyn std::error::Error>> {
    let path = "/home/mattb/code/fit-sdk/Profile.xlsx".to_string();
    let mut excel: Xlsx<_> = open_workbook(path)?;

    let range = excel.worksheet_range("Messages")?;

    let iter_result =
        RangeDeserializerBuilder::new().from_range::<_, MessageRow>(&range)?;

    let mut rows: Vec<MessageRow> = vec![];
    for row in iter_result {
      rows.push(row?);
    }

    Ok(rows)
}
