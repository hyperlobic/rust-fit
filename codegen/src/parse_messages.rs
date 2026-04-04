use crate::messages::MessageRow;

/// One component target within a field's component list.
#[derive(Debug, Clone)]
pub struct ComponentEntry {
    /// Name of the target field that receives these bits.
    pub target_field_name: String,
    /// Number of bits contributed to the target field.
    pub bit_count: u8,
    /// Bit offset within the source field's raw value (LSB = 0).
    pub bit_offset: u8,
}

#[derive(Debug)]
pub struct FitFieldDef {
    pub field_def_num: u8,
    pub name: String,
    pub field_type: String,
    pub is_array: bool,
    pub scale: Option<String>,
    pub offset: Option<String>,
    pub units: Option<String>,
    /// Component bit-fields packed into this field (empty if none).
    pub components: Vec<ComponentEntry>,
}

#[derive(Debug)]
pub struct FitMessageDef {
    pub name: String,
    pub fields: Vec<FitFieldDef>,
}

/// Parses "comp1,comp2" and "12,12" strings into ComponentEntry list.
fn parse_components(components_str: &str, bits_str: &str) -> Vec<ComponentEntry> {
    let names: Vec<&str> = components_str.split(',').map(str::trim).collect();
    let bit_counts: Vec<u8> = bits_str
        .split(',')
        .map(str::trim)
        .filter_map(|s| s.parse::<u8>().ok())
        .collect();

    if names.len() != bit_counts.len() {
        return vec![];
    }

    let mut offset = 0u8;
    names
        .into_iter()
        .zip(bit_counts)
        .map(|(name, bits)| {
            let entry = ComponentEntry {
                target_field_name: name.to_string(),
                bit_count: bits,
                bit_offset: offset,
            };
            offset = offset.saturating_add(bits);
            entry
        })
        .collect()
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

            let components = match (&row.components, &row.bits) {
                (Some(comp_str), Some(bits_str)) => {
                    let comp_str = comp_str.trim();
                    let bits_str = bits_str.trim();
                    if comp_str.is_empty() || bits_str.is_empty() {
                        vec![]
                    } else {
                        parse_components(comp_str, bits_str)
                    }
                }
                _ => vec![],
            };

            if let Some(ref mut msg) = current_message {
                msg.fields.push(FitFieldDef {
                    field_def_num: field_def_num as u8,
                    name: field_name.to_string(),
                    field_type: field_type.to_string(),
                    is_array,
                    scale: row.scale.clone(),
                    offset: row.offset.clone(),
                    units: row.units.clone(),
                    components,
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
