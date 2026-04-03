use crate::messages::MessageRow;

#[derive(Debug)]
pub struct FitFieldDef {
    pub field_def_num: u8,
    pub name: String,
    pub field_type: String,
    pub is_array: bool,
    pub scale: Option<u32>,
    pub offset: Option<i32>,
    pub units: Option<String>,
}

#[derive(Debug)]
pub struct FitMessageDef {
    pub name: String,
    pub fields: Vec<FitFieldDef>,
}

/// Groups raw `MessageRow` data (from the Excel sheet) into structured message definitions.
/// Only primary field rows are included; subfield/component rows (no field_def_number) are skipped.
pub fn parse_messages(rows: &[MessageRow]) -> Vec<FitMessageDef> {
    let mut messages: Vec<FitMessageDef> = vec![];
    let mut current_message: Option<FitMessageDef> = None;

    for row in rows {
        // A new message block starts when message_name is present.
        if let Some(ref msg_name) = row.message_name {
            if let Some(msg) = current_message.take() {
                messages.push(msg);
            }
            current_message = Some(FitMessageDef {
                name: msg_name.clone(),
                fields: vec![],
            });
            continue;
        }

        // A primary field row has field_def_number, field_name, and field_type all set.
        if let (Some(field_def_num), Some(ref field_name), Some(ref field_type)) = (
            row.field_def_number,
            &row.field_name,
            &row.field_type,
        ) {
            // Skip rows where field_name or field_type is blank
            let field_name = field_name.trim();
            let field_type = field_type.trim();
            if field_name.is_empty() || field_type.is_empty() {
                continue;
            }

            let is_array = row
                .array
                .as_deref()
                .map(|a| {
                    let a = a.trim();
                    !a.is_empty() && a != "0"
                })
                .unwrap_or(false);

            if let Some(ref mut msg) = current_message {
                msg.fields.push(FitFieldDef {
                    field_def_num: field_def_num as u8,
                    name: field_name.to_string(),
                    field_type: field_type.to_string(),
                    is_array,
                    scale: row.scale,
                    offset: row.offset,
                    units: row.units.clone(),
                });
            }
        }
    }

    // Don't forget the last message.
    if let Some(msg) = current_message.take() {
        messages.push(msg);
    }

    messages
}
