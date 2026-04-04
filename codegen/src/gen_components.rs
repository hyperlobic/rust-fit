use std::{collections::HashMap, fs, path::Path};

use proc_macro2::TokenStream;
use quote::quote;

use crate::parse_messages::FitMessageDef;
use crate::profile_types::FitType;

/// Resolves a FIT field type name to its base type.
fn resolve_base(field_type: &str, fit_types: &[FitType]) -> &'static str {
    match field_type {
        "enum" | "sint8" | "uint8" | "uint8z" | "sint16" | "uint16" | "uint16z" | "sint32"
        | "uint32" | "uint32z" | "float32" | "float64" | "sint64" | "uint64" | "uint64z"
        | "byte" | "string" => {
            // safe: these are &'static str literals
            match field_type {
                "sint8" => "sint8",
                "uint8" | "uint8z" | "byte" | "enum" => "uint8",
                "sint16" => "sint16",
                "uint16" | "uint16z" => "uint16",
                "sint32" => "sint32",
                "uint32" | "uint32z" => "uint32",
                "float32" => "float32",
                "float64" => "float64",
                "sint64" => "sint64",
                "uint64" | "uint64z" => "uint64",
                "string" => "string",
                _ => "uint8",
            }
        }
        other => fit_types
            .iter()
            .find(|t| t.name == other)
            .map(|t| match t.base_type.as_str() {
                "sint8" => "sint8",
                "uint8" | "uint8z" | "byte" | "enum" => "uint8",
                "sint16" => "sint16",
                "uint16" | "uint16z" => "uint16",
                "sint32" => "sint32",
                "uint32" | "uint32z" => "uint32",
                "float32" => "float32",
                "float64" => "float64",
                "sint64" => "sint64",
                "uint64" | "uint64z" => "uint64",
                _ => "uint8",
            })
            .unwrap_or("uint8"),
    }
}

/// Maps a base type name to the corresponding `DataType` enum variant index.
/// 0=Uint8, 1=Uint16, 2=Uint32, 3=Uint64
fn base_type_code(base: &str) -> u8 {
    match base {
        "sint8" | "uint8" => 0,
        "sint16" | "uint16" => 1,
        "sint32" | "uint32" => 2,
        "sint64" | "uint64" => 3,
        _ => 0,
    }
}

/// A resolved component mapping ready for code generation.
struct ResolvedComponent {
    source_field_def_num: u8,
    target_field_def_num: u8,
    bit_offset: u8,
    bit_count: u8,
    /// 0=Uint8, 1=Uint16, 2=Uint32, 3=Uint64
    target_type_code: u8,
}

fn resolve_components(
    msg: &FitMessageDef,
    fit_types: &[FitType],
) -> Vec<ResolvedComponent> {
    // Build a name → (def_num, type_code) map for this message.
    let field_map: HashMap<&str, (u8, u8)> = msg
        .fields
        .iter()
        .map(|f| {
            let base = resolve_base(&f.field_type, fit_types);
            let code = base_type_code(base);
            (f.name.as_str(), (f.field_def_num, code))
        })
        .collect();

    let mut resolved = vec![];
    for field in &msg.fields {
        for comp in &field.components {
            if let Some(&(target_def_num, target_type_code)) = field_map.get(comp.target_field_name.as_str()) {
                resolved.push(ResolvedComponent {
                    source_field_def_num: field.field_def_num,
                    target_field_def_num: target_def_num,
                    bit_offset: comp.bit_offset,
                    bit_count: comp.bit_count,
                    target_type_code,
                });
            }
        }
    }
    resolved
}

pub fn generate_component_table(
    messages: &[FitMessageDef],
    fit_types: &[FitType],
    mesg_num_map: &HashMap<String, u16>,
    output_file: &str,
) {
    let mut per_message_tokens: Vec<TokenStream> = vec![];
    let mut match_arms: Vec<TokenStream> = vec![];

    for msg in messages {
        let comps = resolve_components(msg, fit_types);
        if comps.is_empty() {
            continue;
        }

        let mesg_num = match mesg_num_map.get(&msg.name) {
            Some(&n) => n,
            None => continue,
        };

        let const_name = format!("COMPS_{}", msg.name.to_ascii_uppercase());
        let const_ident = syn::Ident::new(&const_name, proc_macro2::Span::call_site());

        let entries: Vec<TokenStream> = comps
            .iter()
            .map(|c| {
                let src = c.source_field_def_num;
                let tgt = c.target_field_def_num;
                let off = c.bit_offset;
                let cnt = c.bit_count;
                let typ = c.target_type_code;
                quote! {
                    ComponentDef { source: #src, target: #tgt, bit_offset: #off, bit_count: #cnt, target_type: #typ }
                }
            })
            .collect();

        per_message_tokens.push(quote! {
            static #const_ident: &[ComponentDef] = &[ #(#entries),* ];
        });

        match_arms.push(quote! {
            #mesg_num => #const_ident,
        });
    }

    let tokens = quote! {
        /// Auto-generated, do not edit.

        /// Describes one component bit-field within a source field.
        #[derive(Debug, Clone, Copy)]
        pub struct ComponentDef {
            /// Field def num of the source (packed) field.
            pub source: u8,
            /// Field def num to inject the extracted value into.
            pub target: u8,
            /// Bit offset within the source field's raw value (LSB = 0).
            pub bit_offset: u8,
            /// Number of bits to extract.
            pub bit_count: u8,
            /// Target Data variant: 0=Uint8, 1=Uint16, 2=Uint32, 3=Uint64.
            pub target_type: u8,
        }

        #(#per_message_tokens)*

        /// Returns the component definitions for the given global message number.
        /// Returns an empty slice if the message has no component fields.
        pub fn components_for_message(mesg_num: u16) -> &'static [ComponentDef] {
            match mesg_num {
                #(#match_arms)*
                _ => &[],
            }
        }
    };

    let syntax_tree = syn::parse2(tokens).unwrap();
    let formatted = prettyplease::unparse(&syntax_tree);
    fs::write(Path::new(output_file), formatted).unwrap();
}
