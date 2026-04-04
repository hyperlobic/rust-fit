use std::collections::HashMap;
use std::error::Error;
use std::env;

use rust_fit_codegen::gen_components::generate_component_table;
use rust_fit_codegen::gen_messages::generate_message_structs;
use rust_fit_codegen::gen_profile::generate_code_types;
use rust_fit_codegen::messages::read_messages;
use rust_fit_codegen::parse_messages::parse_messages;
use rust_fit_codegen::profile_types::{convert_types, read_types};

fn main() -> Result<(), Box<dyn Error>> {
    let profile_xlsx = env::args().nth(1)
        .unwrap_or_else(|| "../fit-sdk/Profile.xlsx".to_string());

    if !std::path::Path::new(&profile_xlsx).exists() {
        eprintln!("error: Profile.xlsx not found at '{profile_xlsx}'");
        eprintln!("Download the FIT SDK from https://developer.garmin.com/fit/download/");
        eprintln!("Then run: cargo run -p rust-fit-codegen --bin generate -- <path/to/Profile.xlsx>");
        std::process::exit(1);
    }

    let types_raw = read_types(&profile_xlsx)?;
    let types = convert_types(&types_raw)?;
    generate_code_types(&types, "./src/profile/types.rs");
    println!("Generated src/profile/types.rs");

    // Build message-name → global-mesg-num map from the mesg_num type values.
    let mesg_num_map: HashMap<String, u16> = types
        .iter()
        .find(|t| t.name == "mesg_num")
        .map(|t| {
            t.values
                .iter()
                .filter_map(|v| {
                    let num: u16 = v.value.parse().ok()?;
                    Some((v.name.clone(), num))
                })
                .collect()
        })
        .unwrap_or_default();

    let messages_raw = read_messages(&profile_xlsx)?;
    let messages = parse_messages(&messages_raw);
    generate_message_structs(&messages, &types, "./src/profile/messages.rs");
    println!("Generated src/profile/messages.rs ({} messages)", messages.len());

    generate_component_table(&messages, &types, &mesg_num_map, "./src/profile/components.rs");
    println!("Generated src/profile/components.rs");

    Ok(())
}
