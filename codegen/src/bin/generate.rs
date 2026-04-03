use std::error::Error;

use rust_fit_codegen::gen_messages::generate_message_structs;
use rust_fit_codegen::gen_profile::generate_code_types;
use rust_fit_codegen::messages::read_messages;
use rust_fit_codegen::parse_messages::parse_messages;
use rust_fit_codegen::profile_types::{convert_types, read_types};

fn main() -> Result<(), Box<dyn Error>> {
    let types_csv = read_types("./fit/fit-profile-types.csv")?;
    let types = convert_types(&types_csv)?;
    generate_code_types(&types, "./src/profile/types.rs");
    println!("Generated src/profile/types.rs");

    let messages_xls = read_messages()?;
    let messages = parse_messages(&messages_xls);
    generate_message_structs(&messages, &types, "./src/profile/messages.rs");
    println!("Generated src/profile/messages.rs ({} messages)", messages.len());

    Ok(())
}
