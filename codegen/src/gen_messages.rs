use std::{fs, path::Path};

use heck::*;
use proc_macro2::{Ident, Span, TokenStream};
use quote::{quote, format_ident};

use crate::parse_messages::{FitFieldDef, FitMessageDef};
use crate::profile_types::FitType;

/// Resolves a FIT field type name to its underlying base type name.
fn resolve_base_type<'a>(field_type: &'a str, fit_types: &'a [FitType]) -> &'a str {
    match field_type {
        "enum" | "sint8" | "uint8" | "uint8z" | "sint16" | "uint16" | "uint16z" | "sint32"
        | "uint32" | "uint32z" | "float32" | "float64" | "sint64" | "uint64" | "uint64z"
        | "byte" | "string" => field_type,
        other => fit_types
            .iter()
            .find(|t| t.name == other)
            .map(|t| t.base_type.as_str())
            .unwrap_or("uint8"),
    }
}

/// Returns (rust_scalar_type, data_scalar_variant, data_array_variant) token streams.
fn base_type_tokens(base_type: &str) -> (TokenStream, TokenStream, TokenStream) {
    match base_type {
        "enum" => (quote!(u8), quote!(Data::Enum(v)), quote!(Data::EnumArray(v))),
        "sint8" => (quote!(i8), quote!(Data::Sint8(v)), quote!(Data::Sint8Array(v))),
        "uint8" | "uint8z" => (quote!(u8), quote!(Data::Uint8(v)), quote!(Data::Uint8Array(v))),
        "byte" => (quote!(u8), quote!(Data::Byte(v)), quote!(Data::ByteArray(v))),
        "sint16" => (quote!(i16), quote!(Data::Sint16(v)), quote!(Data::Sint16Array(v))),
        "uint16" | "uint16z" => (quote!(u16), quote!(Data::Uint16(v)), quote!(Data::Uint16Array(v))),
        "sint32" => (quote!(i32), quote!(Data::Sint32(v)), quote!(Data::Sint32Array(v))),
        "uint32" | "uint32z" => (quote!(u32), quote!(Data::Uint32(v)), quote!(Data::Uint32Array(v))),
        "float32" => (quote!(f32), quote!(Data::Float32(v)), quote!(Data::Float32Array(v))),
        "float64" => (quote!(f64), quote!(Data::Float64(v)), quote!(Data::Float64Array(v))),
        "sint64" => (quote!(i64), quote!(Data::Sint64(v)), quote!(Data::Sint64Array(v))),
        "uint64" | "uint64z" => (quote!(u64), quote!(Data::Uint64(v)), quote!(Data::Uint64Array(v))),
        "string" => (quote!(String), quote!(Data::String(v)), quote!(Data::String(v))),
        _ => (quote!(u8), quote!(Data::Uint8(v)), quote!(Data::Uint8Array(v))),
    }
}

/// Rust keywords that must not be used as field names.
fn is_rust_keyword(name: &str) -> bool {
    matches!(
        name,
        "as" | "async" | "await" | "break" | "const" | "continue" | "crate" | "dyn"
            | "else" | "enum" | "extern" | "false" | "fn" | "for" | "if" | "impl" | "in"
            | "let" | "loop" | "match" | "mod" | "move" | "mut" | "pub" | "ref" | "return"
            | "self" | "Self" | "static" | "struct" | "super" | "trait" | "true" | "type"
            | "union" | "unsafe" | "use" | "where" | "while"
    )
}

fn sanitize_field_name(name: &str) -> String {
    let snake = name.to_snake_case();
    if is_rust_keyword(&snake) {
        format!("{}_", snake)
    } else {
        snake
    }
}

/// Parse the first numeric value from a comma-separated scale/offset string.
/// Returns None if the string is absent, empty, or unparseable.
fn parse_first_f64(s: &Option<String>) -> Option<f64> {
    s.as_deref()
        .and_then(|s| s.split(',').next())
        .and_then(|s| s.trim().parse::<f64>().ok())
}

/// Returns (scale, offset) for a field, defaulting to (1.0, 0.0) when absent.
fn field_scale_offset(field: &FitFieldDef) -> (f64, f64) {
    let scale = parse_first_f64(&field.scale).unwrap_or(1.0);
    let offset = parse_first_f64(&field.offset).unwrap_or(0.0);
    (scale, offset)
}

/// Returns true if this field should be converted to f64 via scale/offset.
/// Array fields and string fields are excluded.
fn needs_scaling(field: &FitFieldDef, fit_types: &[FitType]) -> bool {
    if field.is_array {
        return false;
    }
    let base = resolve_base_type(&field.field_type, fit_types);
    if base == "string" || base == "float32" || base == "float64" {
        return false;
    }
    let (scale, offset) = field_scale_offset(field);
    scale != 1.0 || offset != 0.0
}

fn generate_field_extractor(field: &FitFieldDef, fit_types: &[FitType]) -> TokenStream {
    let base = resolve_base_type(&field.field_type, fit_types);
    let (_rust_type, scalar_pat, array_pat) = base_type_tokens(base);
    let field_ident = format_ident!("{}", sanitize_field_name(&field.name));
    let def_num = field.field_def_num;
    let is_string = base == "string";

    if needs_scaling(field, fit_types) {
        let (scale, offset) = field_scale_offset(field);
        // Emit scale/offset as literals so they round-trip exactly.
        let scale_lit = proc_macro2::Literal::f64_suffixed(scale);
        let offset_lit = proc_macro2::Literal::f64_suffixed(offset);
        quote! {
            #field_ident: match msg.data(#def_num) {
                Some(#scalar_pat) => Some(*v as f64 / #scale_lit - #offset_lit),
                _ => None,
            }
        }
    } else if field.is_array && !is_string {
        quote! {
            #field_ident: match msg.data(#def_num) {
                Some(#array_pat) => Some(v.clone()),
                _ => None,
            }
        }
    } else if is_string {
        quote! {
            #field_ident: match msg.data(#def_num) {
                Some(#scalar_pat) => Some(v.clone()),
                _ => None,
            }
        }
    } else {
        quote! {
            #field_ident: match msg.data(#def_num) {
                Some(#scalar_pat) => Some(*v),
                _ => None,
            }
        }
    }
}

fn generate_field_decl(field: &FitFieldDef, fit_types: &[FitType]) -> TokenStream {
    let base = resolve_base_type(&field.field_type, fit_types);
    let (rust_type, _, _array_pat) = base_type_tokens(base);
    let field_ident = format_ident!("{}", sanitize_field_name(&field.name));

    if needs_scaling(field, fit_types) {
        quote! { pub #field_ident: Option<f64> }
    } else if field.is_array && base != "string" {
        quote! { pub #field_ident: Option<Vec<#rust_type>> }
    } else {
        quote! { pub #field_ident: Option<#rust_type> }
    }
}

fn generate_message_struct(msg: &FitMessageDef, fit_types: &[FitType]) -> TokenStream {
    let struct_name = Ident::new(&format!("{}Message", msg.name.to_pascal_case()), Span::call_site());

    let field_decls: Vec<TokenStream> = msg
        .fields
        .iter()
        .map(|f| generate_field_decl(f, fit_types))
        .collect();

    let field_extractors: Vec<TokenStream> = msg
        .fields
        .iter()
        .map(|f| generate_field_extractor(f, fit_types))
        .collect();

    quote! {
        #[derive(Debug)]
        pub struct #struct_name {
            #(#field_decls),*
        }

        impl #struct_name {
            pub fn from_data_message(msg: &DataMessage) -> Self {
                Self {
                    #(#field_extractors),*
                }
            }
        }
    }
}

pub fn generate_message_structs(messages: &[FitMessageDef], fit_types: &[FitType], output_file: &str) {
    let mut tokens: TokenStream = quote! {
        /// Auto-generated, do not edit.
        use crate::protocol::{Data, DataMessage};
    };

    for msg in messages {
        if msg.fields.is_empty() {
            continue;
        }
        tokens.extend(generate_message_struct(msg, fit_types));
    }

    let syntax_tree = syn::parse2(tokens).unwrap();
    let formatted = prettyplease::unparse(&syntax_tree);

    fs::write(Path::new(output_file), formatted).unwrap();
}
