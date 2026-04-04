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
static COMPS_SESSION: &[ComponentDef] = &[
    ComponentDef {
        source: 14u8,
        target: 124u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 15u8,
        target: 125u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 49u8,
        target: 126u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 50u8,
        target: 128u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 71u8,
        target: 127u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 147u8,
        target: 169u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 1u8,
    },
    ComponentDef {
        source: 148u8,
        target: 170u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 1u8,
    },
    ComponentDef {
        source: 149u8,
        target: 180u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 1u8,
    },
];
static COMPS_LAP: &[ComponentDef] = &[
    ComponentDef {
        source: 13u8,
        target: 110u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 14u8,
        target: 111u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 42u8,
        target: 112u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 43u8,
        target: 114u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 62u8,
        target: 113u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 147u8,
        target: 136u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 1u8,
    },
    ComponentDef {
        source: 148u8,
        target: 137u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 1u8,
    },
];
static COMPS_LENGTH: &[ComponentDef] = &[
    ComponentDef {
        source: 24u8,
        target: 22u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 1u8,
    },
    ComponentDef {
        source: 25u8,
        target: 23u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 1u8,
    },
];
static COMPS_RECORD: &[ComponentDef] = &[
    ComponentDef {
        source: 2u8,
        target: 78u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 6u8,
        target: 73u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 8u8,
        target: 6u8,
        bit_offset: 0u8,
        bit_count: 12u8,
        target_type: 1u8,
    },
    ComponentDef {
        source: 8u8,
        target: 5u8,
        bit_offset: 12u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 18u8,
        target: 19u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 28u8,
        target: 29u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 99u8,
        target: 108u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 1u8,
    },
];
static COMPS_EVENT: &[ComponentDef] = &[
    ComponentDef {
        source: 2u8,
        target: 3u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
];
static COMPS_JUMP: &[ComponentDef] = &[
    ComponentDef {
        source: 7u8,
        target: 8u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
];
static COMPS_SEGMENT_POINT: &[ComponentDef] = &[
    ComponentDef {
        source: 4u8,
        target: 6u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
];
static COMPS_SEGMENT_LAP: &[ComponentDef] = &[
    ComponentDef {
        source: 34u8,
        target: 91u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 35u8,
        target: 92u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 54u8,
        target: 93u8,
        bit_offset: 0u8,
        bit_count: 16u8,
        target_type: 2u8,
    },
];
static COMPS_MONITORING: &[ComponentDef] = &[
    ComponentDef {
        source: 24u8,
        target: 5u8,
        bit_offset: 0u8,
        bit_count: 5u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 24u8,
        target: 28u8,
        bit_offset: 5u8,
        bit_count: 3u8,
        target_type: 0u8,
    },
];
static COMPS_HR: &[ComponentDef] = &[
    ComponentDef {
        source: 1u8,
        target: 0u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 1u8,
    },
    ComponentDef {
        source: 10u8,
        target: 9u8,
        bit_offset: 0u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 10u8,
        target: 9u8,
        bit_offset: 12u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 10u8,
        target: 9u8,
        bit_offset: 24u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 10u8,
        target: 9u8,
        bit_offset: 36u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 10u8,
        target: 9u8,
        bit_offset: 48u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 10u8,
        target: 9u8,
        bit_offset: 60u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 10u8,
        target: 9u8,
        bit_offset: 72u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 10u8,
        target: 9u8,
        bit_offset: 84u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 10u8,
        target: 9u8,
        bit_offset: 96u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
    ComponentDef {
        source: 10u8,
        target: 9u8,
        bit_offset: 108u8,
        bit_count: 12u8,
        target_type: 2u8,
    },
];
static COMPS_ANT_RX: &[ComponentDef] = &[
    ComponentDef {
        source: 2u8,
        target: 3u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 8u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 16u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 24u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 32u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 40u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 48u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 56u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 64u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
];
static COMPS_ANT_TX: &[ComponentDef] = &[
    ComponentDef {
        source: 2u8,
        target: 3u8,
        bit_offset: 0u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 8u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 16u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 24u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 32u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 40u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 48u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 56u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 2u8,
        target: 4u8,
        bit_offset: 64u8,
        bit_count: 8u8,
        target_type: 0u8,
    },
];
static COMPS_EXD_DATA_FIELD_CONFIGURATION: &[ComponentDef] = &[
    ComponentDef {
        source: 1u8,
        target: 2u8,
        bit_offset: 0u8,
        bit_count: 4u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 1u8,
        target: 3u8,
        bit_offset: 4u8,
        bit_count: 4u8,
        target_type: 0u8,
    },
];
static COMPS_EXD_DATA_CONCEPT_CONFIGURATION: &[ComponentDef] = &[
    ComponentDef {
        source: 1u8,
        target: 2u8,
        bit_offset: 0u8,
        bit_count: 4u8,
        target_type: 0u8,
    },
    ComponentDef {
        source: 1u8,
        target: 3u8,
        bit_offset: 4u8,
        bit_count: 4u8,
        target_type: 0u8,
    },
];
/// Returns the component definitions for the given global message number.
/// Returns an empty slice if the message has no component fields.
pub fn components_for_message(mesg_num: u16) -> &'static [ComponentDef] {
    match mesg_num {
        18u16 => COMPS_SESSION,
        19u16 => COMPS_LAP,
        101u16 => COMPS_LENGTH,
        20u16 => COMPS_RECORD,
        21u16 => COMPS_EVENT,
        285u16 => COMPS_JUMP,
        150u16 => COMPS_SEGMENT_POINT,
        142u16 => COMPS_SEGMENT_LAP,
        55u16 => COMPS_MONITORING,
        132u16 => COMPS_HR,
        80u16 => COMPS_ANT_RX,
        81u16 => COMPS_ANT_TX,
        201u16 => COMPS_EXD_DATA_FIELD_CONFIGURATION,
        202u16 => COMPS_EXD_DATA_CONCEPT_CONFIGURATION,
        _ => &[],
    }
}
