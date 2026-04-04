/// Auto-generated, do not edit.
use crate::protocol::{Data, DataMessage};
#[derive(Debug)]
pub struct FileIdMessage {
    pub type_: Option<u8>,
    pub manufacturer: Option<u16>,
    pub product: Option<u16>,
    pub serial_number: Option<u32>,
    pub time_created: Option<u32>,
    pub number: Option<u16>,
    pub product_name: Option<String>,
}
impl FileIdMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            type_: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            manufacturer: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            product: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            serial_number: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            time_created: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            number: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            product_name: match msg.data(8u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct FileCreatorMessage {
    pub software_version: Option<u16>,
    pub hardware_version: Option<u8>,
}
impl FileCreatorMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            software_version: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            hardware_version: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct TimestampCorrelationMessage {
    pub timestamp: Option<u32>,
    pub fractional_timestamp: Option<f64>,
    pub system_timestamp: Option<u32>,
    pub fractional_system_timestamp: Option<f64>,
    pub local_timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub system_timestamp_ms: Option<u16>,
}
impl TimestampCorrelationMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            fractional_timestamp: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 32768f64 - 0f64),
                _ => None,
            },
            system_timestamp: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            fractional_system_timestamp: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 32768f64 - 0f64),
                _ => None,
            },
            local_timestamp: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            system_timestamp_ms: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SoftwareMessage {
    pub message_index: Option<u16>,
    pub version: Option<f64>,
    pub part_number: Option<String>,
}
impl SoftwareMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            version: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            part_number: match msg.data(5u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SlaveDeviceMessage {
    pub manufacturer: Option<u16>,
    pub product: Option<u16>,
}
impl SlaveDeviceMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            manufacturer: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            product: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct CapabilitiesMessage {
    pub languages: Option<Vec<u8>>,
    pub sports: Option<Vec<u8>>,
    pub workouts_supported: Option<u32>,
    pub connectivity_supported: Option<u32>,
}
impl CapabilitiesMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            languages: match msg.data(0u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            sports: match msg.data(1u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            workouts_supported: match msg.data(21u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            connectivity_supported: match msg.data(23u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct FileCapabilitiesMessage {
    pub message_index: Option<u16>,
    pub type_: Option<u8>,
    pub flags: Option<u8>,
    pub directory: Option<String>,
    pub max_count: Option<u16>,
    pub max_size: Option<u32>,
}
impl FileCapabilitiesMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            type_: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            flags: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            directory: match msg.data(2u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            max_count: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            max_size: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct MesgCapabilitiesMessage {
    pub message_index: Option<u16>,
    pub file: Option<u8>,
    pub mesg_num: Option<u16>,
    pub count_type: Option<u8>,
    pub count: Option<u16>,
}
impl MesgCapabilitiesMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            file: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            mesg_num: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            count_type: match msg.data(2u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            count: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct FieldCapabilitiesMessage {
    pub message_index: Option<u16>,
    pub file: Option<u8>,
    pub mesg_num: Option<u16>,
    pub field_num: Option<u8>,
    pub count: Option<u16>,
}
impl FieldCapabilitiesMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            file: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            mesg_num: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            field_num: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            count: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct DeviceSettingsMessage {
    pub active_time_zone: Option<u8>,
    pub utc_offset: Option<u32>,
    pub time_offset: Option<Vec<u32>>,
    pub time_mode: Option<Vec<u8>>,
    pub time_zone_offset: Option<Vec<i8>>,
    pub backlight_mode: Option<u8>,
    pub activity_tracker_enabled: Option<u8>,
    pub clock_time: Option<u32>,
    pub pages_enabled: Option<Vec<u16>>,
    pub move_alert_enabled: Option<u8>,
    pub date_mode: Option<u8>,
    pub display_orientation: Option<u8>,
    pub mounting_side: Option<u8>,
    pub default_page: Option<Vec<u16>>,
    pub autosync_min_steps: Option<u16>,
    pub autosync_min_time: Option<u16>,
    pub lactate_threshold_autodetect_enabled: Option<u8>,
    pub ble_auto_upload_enabled: Option<u8>,
    pub auto_sync_frequency: Option<u8>,
    pub auto_activity_detect: Option<u32>,
    pub number_of_screens: Option<u8>,
    pub smart_notification_display_orientation: Option<u8>,
    pub tap_interface: Option<u8>,
    pub tap_sensitivity: Option<u8>,
}
impl DeviceSettingsMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            active_time_zone: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            utc_offset: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            time_offset: match msg.data(2u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_mode: match msg.data(4u8) {
                Some(Data::EnumArray(v)) => Some(v.clone()),
                _ => None,
            },
            time_zone_offset: match msg.data(5u8) {
                Some(Data::Sint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            backlight_mode: match msg.data(12u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            activity_tracker_enabled: match msg.data(36u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            clock_time: match msg.data(39u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            pages_enabled: match msg.data(40u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            move_alert_enabled: match msg.data(46u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            date_mode: match msg.data(47u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            display_orientation: match msg.data(55u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            mounting_side: match msg.data(56u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            default_page: match msg.data(57u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            autosync_min_steps: match msg.data(58u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            autosync_min_time: match msg.data(59u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            lactate_threshold_autodetect_enabled: match msg.data(80u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            ble_auto_upload_enabled: match msg.data(86u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            auto_sync_frequency: match msg.data(89u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            auto_activity_detect: match msg.data(90u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            number_of_screens: match msg.data(94u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            smart_notification_display_orientation: match msg.data(95u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            tap_interface: match msg.data(134u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            tap_sensitivity: match msg.data(174u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct UserProfileMessage {
    pub message_index: Option<u16>,
    pub friendly_name: Option<String>,
    pub gender: Option<u8>,
    pub age: Option<u8>,
    pub height: Option<f64>,
    pub weight: Option<f64>,
    pub language: Option<u8>,
    pub elev_setting: Option<u8>,
    pub weight_setting: Option<u8>,
    pub resting_heart_rate: Option<u8>,
    pub default_max_running_heart_rate: Option<u8>,
    pub default_max_biking_heart_rate: Option<u8>,
    pub default_max_heart_rate: Option<u8>,
    pub hr_setting: Option<u8>,
    pub speed_setting: Option<u8>,
    pub dist_setting: Option<u8>,
    pub power_setting: Option<u8>,
    pub activity_class: Option<u8>,
    pub position_setting: Option<u8>,
    pub temperature_setting: Option<u8>,
    pub local_id: Option<u16>,
    pub global_id: Option<Vec<u8>>,
    pub wake_time: Option<u32>,
    pub sleep_time: Option<u32>,
    pub height_setting: Option<u8>,
    pub user_running_step_length: Option<f64>,
    pub user_walking_step_length: Option<f64>,
    pub depth_setting: Option<u8>,
    pub dive_count: Option<u32>,
}
impl UserProfileMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            friendly_name: match msg.data(0u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            gender: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            age: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            height: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            weight: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            language: match msg.data(5u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            elev_setting: match msg.data(6u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            weight_setting: match msg.data(7u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            resting_heart_rate: match msg.data(8u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            default_max_running_heart_rate: match msg.data(9u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            default_max_biking_heart_rate: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            default_max_heart_rate: match msg.data(11u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            hr_setting: match msg.data(12u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            speed_setting: match msg.data(13u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            dist_setting: match msg.data(14u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            power_setting: match msg.data(16u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            activity_class: match msg.data(17u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            position_setting: match msg.data(18u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            temperature_setting: match msg.data(21u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            local_id: match msg.data(22u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            global_id: match msg.data(23u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
            wake_time: match msg.data(28u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            sleep_time: match msg.data(29u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            height_setting: match msg.data(30u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            user_running_step_length: match msg.data(31u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            user_walking_step_length: match msg.data(32u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            depth_setting: match msg.data(47u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            dive_count: match msg.data(49u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct HrmProfileMessage {
    pub message_index: Option<u16>,
    pub enabled: Option<u8>,
    pub hrm_ant_id: Option<u16>,
    pub log_hrv: Option<u8>,
    pub hrm_ant_id_trans_type: Option<u8>,
}
impl HrmProfileMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            enabled: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            hrm_ant_id: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            log_hrv: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            hrm_ant_id_trans_type: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SdmProfileMessage {
    pub message_index: Option<u16>,
    pub enabled: Option<u8>,
    pub sdm_ant_id: Option<u16>,
    pub sdm_cal_factor: Option<f64>,
    pub odometer: Option<f64>,
    pub speed_source: Option<u8>,
    pub sdm_ant_id_trans_type: Option<u8>,
    pub odometer_rollover: Option<u8>,
}
impl SdmProfileMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            enabled: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            sdm_ant_id: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sdm_cal_factor: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            odometer: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            speed_source: match msg.data(4u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            sdm_ant_id_trans_type: match msg.data(5u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            odometer_rollover: match msg.data(7u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct BikeProfileMessage {
    pub message_index: Option<u16>,
    pub name: Option<String>,
    pub sport: Option<u8>,
    pub sub_sport: Option<u8>,
    pub odometer: Option<f64>,
    pub bike_spd_ant_id: Option<u16>,
    pub bike_cad_ant_id: Option<u16>,
    pub bike_spdcad_ant_id: Option<u16>,
    pub bike_power_ant_id: Option<u16>,
    pub custom_wheelsize: Option<f64>,
    pub auto_wheelsize: Option<f64>,
    pub bike_weight: Option<f64>,
    pub power_cal_factor: Option<f64>,
    pub auto_wheel_cal: Option<u8>,
    pub auto_power_zero: Option<u8>,
    pub id: Option<u8>,
    pub spd_enabled: Option<u8>,
    pub cad_enabled: Option<u8>,
    pub spdcad_enabled: Option<u8>,
    pub power_enabled: Option<u8>,
    pub crank_length: Option<f64>,
    pub enabled: Option<u8>,
    pub bike_spd_ant_id_trans_type: Option<u8>,
    pub bike_cad_ant_id_trans_type: Option<u8>,
    pub bike_spdcad_ant_id_trans_type: Option<u8>,
    pub bike_power_ant_id_trans_type: Option<u8>,
    pub odometer_rollover: Option<u8>,
    pub front_gear_num: Option<u8>,
    pub front_gear: Option<Vec<u8>>,
    pub rear_gear_num: Option<u8>,
    pub rear_gear: Option<Vec<u8>>,
    pub shimano_di2_enabled: Option<u8>,
}
impl BikeProfileMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(0u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            sport: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            sub_sport: match msg.data(2u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            odometer: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            bike_spd_ant_id: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            bike_cad_ant_id: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            bike_spdcad_ant_id: match msg.data(6u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            bike_power_ant_id: match msg.data(7u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            custom_wheelsize: match msg.data(8u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            auto_wheelsize: match msg.data(9u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            bike_weight: match msg.data(10u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            power_cal_factor: match msg.data(11u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            auto_wheel_cal: match msg.data(12u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            auto_power_zero: match msg.data(13u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            id: match msg.data(14u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            spd_enabled: match msg.data(15u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            cad_enabled: match msg.data(16u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            spdcad_enabled: match msg.data(17u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            power_enabled: match msg.data(18u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            crank_length: match msg.data(19u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - -110f64),
                _ => None,
            },
            enabled: match msg.data(20u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            bike_spd_ant_id_trans_type: match msg.data(21u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            bike_cad_ant_id_trans_type: match msg.data(22u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            bike_spdcad_ant_id_trans_type: match msg.data(23u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            bike_power_ant_id_trans_type: match msg.data(24u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            odometer_rollover: match msg.data(37u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            front_gear_num: match msg.data(38u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            front_gear: match msg.data(39u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            rear_gear_num: match msg.data(40u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            rear_gear: match msg.data(41u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            shimano_di2_enabled: match msg.data(44u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ConnectivityMessage {
    pub bluetooth_enabled: Option<u8>,
    pub bluetooth_le_enabled: Option<u8>,
    pub ant_enabled: Option<u8>,
    pub name: Option<String>,
    pub live_tracking_enabled: Option<u8>,
    pub weather_conditions_enabled: Option<u8>,
    pub weather_alerts_enabled: Option<u8>,
    pub auto_activity_upload_enabled: Option<u8>,
    pub course_download_enabled: Option<u8>,
    pub workout_download_enabled: Option<u8>,
    pub gps_ephemeris_download_enabled: Option<u8>,
    pub incident_detection_enabled: Option<u8>,
    pub grouptrack_enabled: Option<u8>,
}
impl ConnectivityMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            bluetooth_enabled: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            bluetooth_le_enabled: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            ant_enabled: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(3u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            live_tracking_enabled: match msg.data(4u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            weather_conditions_enabled: match msg.data(5u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            weather_alerts_enabled: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            auto_activity_upload_enabled: match msg.data(7u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            course_download_enabled: match msg.data(8u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            workout_download_enabled: match msg.data(9u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            gps_ephemeris_download_enabled: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            incident_detection_enabled: match msg.data(11u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            grouptrack_enabled: match msg.data(12u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct WatchfaceSettingsMessage {
    pub message_index: Option<u16>,
    pub mode: Option<u8>,
    pub layout: Option<u8>,
}
impl WatchfaceSettingsMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            mode: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            layout: match msg.data(1u8) {
                Some(Data::Byte(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct OhrSettingsMessage {
    pub timestamp: Option<u32>,
    pub enabled: Option<u8>,
}
impl OhrSettingsMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            enabled: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct TimeInZoneMessage {
    pub timestamp: Option<u32>,
    pub reference_mesg: Option<u16>,
    pub reference_index: Option<u16>,
    pub time_in_hr_zone: Option<Vec<u32>>,
    pub time_in_speed_zone: Option<Vec<u32>>,
    pub time_in_cadence_zone: Option<Vec<u32>>,
    pub time_in_power_zone: Option<Vec<u32>>,
    pub hr_zone_high_boundary: Option<Vec<u8>>,
    pub speed_zone_high_boundary: Option<Vec<u16>>,
    pub cadence_zone_high_bondary: Option<Vec<u8>>,
    pub power_zone_high_boundary: Option<Vec<u16>>,
    pub hr_calc_type: Option<u8>,
    pub max_heart_rate: Option<u8>,
    pub resting_heart_rate: Option<u8>,
    pub threshold_heart_rate: Option<u8>,
    pub pwr_calc_type: Option<u8>,
    pub functional_threshold_power: Option<u16>,
}
impl TimeInZoneMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            reference_mesg: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            reference_index: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            time_in_hr_zone: match msg.data(2u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_speed_zone: match msg.data(3u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_cadence_zone: match msg.data(4u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_power_zone: match msg.data(5u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            hr_zone_high_boundary: match msg.data(6u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            speed_zone_high_boundary: match msg.data(7u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            cadence_zone_high_bondary: match msg.data(8u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            power_zone_high_boundary: match msg.data(9u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            hr_calc_type: match msg.data(10u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            max_heart_rate: match msg.data(11u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            resting_heart_rate: match msg.data(12u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            threshold_heart_rate: match msg.data(13u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            pwr_calc_type: match msg.data(14u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            functional_threshold_power: match msg.data(15u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ZonesTargetMessage {
    pub max_heart_rate: Option<u8>,
    pub threshold_heart_rate: Option<u8>,
    pub functional_threshold_power: Option<u16>,
    pub hr_calc_type: Option<u8>,
    pub pwr_calc_type: Option<u8>,
}
impl ZonesTargetMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            max_heart_rate: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            threshold_heart_rate: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            functional_threshold_power: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            hr_calc_type: match msg.data(5u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            pwr_calc_type: match msg.data(7u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SportMessage {
    pub sport: Option<u8>,
    pub sub_sport: Option<u8>,
    pub name: Option<String>,
}
impl SportMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            sport: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            sub_sport: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(3u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct HrZoneMessage {
    pub message_index: Option<u16>,
    pub high_bpm: Option<u8>,
    pub name: Option<String>,
}
impl HrZoneMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            high_bpm: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(2u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SpeedZoneMessage {
    pub message_index: Option<u16>,
    pub high_value: Option<f64>,
    pub name: Option<String>,
}
impl SpeedZoneMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            high_value: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            name: match msg.data(1u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct CadenceZoneMessage {
    pub message_index: Option<u16>,
    pub high_value: Option<u8>,
    pub name: Option<String>,
}
impl CadenceZoneMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            high_value: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(1u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct PowerZoneMessage {
    pub message_index: Option<u16>,
    pub high_value: Option<u16>,
    pub name: Option<String>,
}
impl PowerZoneMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            high_value: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(2u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct MetZoneMessage {
    pub message_index: Option<u16>,
    pub high_bpm: Option<u8>,
    pub calories: Option<f64>,
    pub fat_calories: Option<f64>,
}
impl MetZoneMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            high_bpm: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            calories: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            fat_calories: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct DiveSettingsMessage {
    pub timestamp: Option<u32>,
    pub message_index: Option<u16>,
    pub name: Option<String>,
    pub model: Option<u8>,
    pub gf_low: Option<u8>,
    pub gf_high: Option<u8>,
    pub water_type: Option<u8>,
    pub water_density: Option<f32>,
    pub po2_warn: Option<f64>,
    pub po2_critical: Option<f64>,
    pub po2_deco: Option<f64>,
    pub safety_stop_enabled: Option<u8>,
    pub bottom_depth: Option<f32>,
    pub bottom_time: Option<u32>,
    pub apnea_countdown_enabled: Option<u8>,
    pub apnea_countdown_time: Option<u32>,
    pub backlight_mode: Option<u8>,
    pub backlight_brightness: Option<u8>,
    pub backlight_timeout: Option<u8>,
    pub repeat_dive_interval: Option<u16>,
    pub safety_stop_time: Option<u16>,
    pub heart_rate_source_type: Option<u8>,
    pub heart_rate_source: Option<u8>,
    pub travel_gas: Option<u16>,
    pub ccr_low_setpoint_switch_mode: Option<u8>,
    pub ccr_low_setpoint: Option<f64>,
    pub ccr_low_setpoint_depth: Option<f64>,
    pub ccr_high_setpoint_switch_mode: Option<u8>,
    pub ccr_high_setpoint: Option<f64>,
    pub ccr_high_setpoint_depth: Option<f64>,
    pub gas_consumption_display: Option<u8>,
    pub up_key_enabled: Option<u8>,
    pub dive_sounds: Option<u8>,
    pub last_stop_multiple: Option<f64>,
    pub no_fly_time_mode: Option<u8>,
}
impl DiveSettingsMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(0u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            model: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            gf_low: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            gf_high: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            water_type: match msg.data(4u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            water_density: match msg.data(5u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            po2_warn: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            po2_critical: match msg.data(7u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            po2_deco: match msg.data(8u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            safety_stop_enabled: match msg.data(9u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            bottom_depth: match msg.data(10u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            bottom_time: match msg.data(11u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            apnea_countdown_enabled: match msg.data(12u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            apnea_countdown_time: match msg.data(13u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            backlight_mode: match msg.data(14u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            backlight_brightness: match msg.data(15u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            backlight_timeout: match msg.data(16u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            repeat_dive_interval: match msg.data(17u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            safety_stop_time: match msg.data(18u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            heart_rate_source_type: match msg.data(19u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            heart_rate_source: match msg.data(20u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            travel_gas: match msg.data(21u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            ccr_low_setpoint_switch_mode: match msg.data(22u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            ccr_low_setpoint: match msg.data(23u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            ccr_low_setpoint_depth: match msg.data(24u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            ccr_high_setpoint_switch_mode: match msg.data(25u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            ccr_high_setpoint: match msg.data(26u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            ccr_high_setpoint_depth: match msg.data(27u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            gas_consumption_display: match msg.data(29u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            up_key_enabled: match msg.data(30u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            dive_sounds: match msg.data(35u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            last_stop_multiple: match msg.data(36u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            no_fly_time_mode: match msg.data(37u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct DiveAlarmMessage {
    pub message_index: Option<u16>,
    pub depth: Option<f64>,
    pub time: Option<i32>,
    pub enabled: Option<u8>,
    pub alarm_type: Option<u8>,
    pub sound: Option<u8>,
    pub dive_types: Option<Vec<u8>>,
    pub id: Option<u32>,
    pub popup_enabled: Option<u8>,
    pub trigger_on_descent: Option<u8>,
    pub trigger_on_ascent: Option<u8>,
    pub repeating: Option<u8>,
    pub speed: Option<f64>,
}
impl DiveAlarmMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            depth: match msg.data(0u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            time: match msg.data(1u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            enabled: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            alarm_type: match msg.data(3u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            sound: match msg.data(4u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            dive_types: match msg.data(5u8) {
                Some(Data::EnumArray(v)) => Some(v.clone()),
                _ => None,
            },
            id: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            popup_enabled: match msg.data(7u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            trigger_on_descent: match msg.data(8u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            trigger_on_ascent: match msg.data(9u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            repeating: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            speed: match msg.data(11u8) {
                Some(Data::Sint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct DiveApneaAlarmMessage {
    pub message_index: Option<u16>,
    pub depth: Option<f64>,
    pub time: Option<i32>,
    pub enabled: Option<u8>,
    pub alarm_type: Option<u8>,
    pub sound: Option<u8>,
    pub dive_types: Option<Vec<u8>>,
    pub id: Option<u32>,
    pub popup_enabled: Option<u8>,
    pub trigger_on_descent: Option<u8>,
    pub trigger_on_ascent: Option<u8>,
    pub repeating: Option<u8>,
    pub speed: Option<f64>,
}
impl DiveApneaAlarmMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            depth: match msg.data(0u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            time: match msg.data(1u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            enabled: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            alarm_type: match msg.data(3u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            sound: match msg.data(4u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            dive_types: match msg.data(5u8) {
                Some(Data::EnumArray(v)) => Some(v.clone()),
                _ => None,
            },
            id: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            popup_enabled: match msg.data(7u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            trigger_on_descent: match msg.data(8u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            trigger_on_ascent: match msg.data(9u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            repeating: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            speed: match msg.data(11u8) {
                Some(Data::Sint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct DiveGasMessage {
    pub message_index: Option<u16>,
    pub helium_content: Option<u8>,
    pub oxygen_content: Option<u8>,
    pub status: Option<u8>,
    pub mode: Option<u8>,
}
impl DiveGasMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            helium_content: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            oxygen_content: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            status: match msg.data(2u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            mode: match msg.data(3u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct GoalMessage {
    pub message_index: Option<u16>,
    pub sport: Option<u8>,
    pub sub_sport: Option<u8>,
    pub start_date: Option<u32>,
    pub end_date: Option<u32>,
    pub type_: Option<u8>,
    pub value: Option<u32>,
    pub repeat: Option<u8>,
    pub target_value: Option<u32>,
    pub recurrence: Option<u8>,
    pub recurrence_value: Option<u16>,
    pub enabled: Option<u8>,
    pub source: Option<u8>,
}
impl GoalMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sport: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            sub_sport: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            start_date: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            end_date: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            type_: match msg.data(4u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            value: match msg.data(5u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            repeat: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            target_value: match msg.data(7u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            recurrence: match msg.data(8u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            recurrence_value: match msg.data(9u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            enabled: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            source: match msg.data(11u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ActivityMessage {
    pub timestamp: Option<u32>,
    pub total_timer_time: Option<f64>,
    pub num_sessions: Option<u16>,
    pub type_: Option<u8>,
    pub event: Option<u8>,
    pub event_type: Option<u8>,
    pub local_timestamp: Option<u32>,
    pub event_group: Option<u8>,
}
impl ActivityMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            total_timer_time: match msg.data(0u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            num_sessions: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            type_: match msg.data(2u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            event: match msg.data(3u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            event_type: match msg.data(4u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            local_timestamp: match msg.data(5u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            event_group: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SessionMessage {
    pub message_index: Option<u16>,
    pub timestamp: Option<u32>,
    pub event: Option<u8>,
    pub event_type: Option<u8>,
    pub start_time: Option<u32>,
    pub start_position_lat: Option<i32>,
    pub start_position_long: Option<i32>,
    pub sport: Option<u8>,
    pub sub_sport: Option<u8>,
    pub total_elapsed_time: Option<f64>,
    pub total_timer_time: Option<f64>,
    pub total_distance: Option<f64>,
    pub total_cycles: Option<u32>,
    pub total_calories: Option<u16>,
    pub total_fat_calories: Option<u16>,
    pub avg_speed: Option<f64>,
    pub max_speed: Option<f64>,
    pub avg_heart_rate: Option<u8>,
    pub max_heart_rate: Option<u8>,
    pub avg_cadence: Option<u8>,
    pub max_cadence: Option<u8>,
    pub avg_power: Option<u16>,
    pub max_power: Option<u16>,
    pub total_ascent: Option<u16>,
    pub total_descent: Option<u16>,
    pub total_training_effect: Option<f64>,
    pub first_lap_index: Option<u16>,
    pub num_laps: Option<u16>,
    pub event_group: Option<u8>,
    pub trigger: Option<u8>,
    pub nec_lat: Option<i32>,
    pub nec_long: Option<i32>,
    pub swc_lat: Option<i32>,
    pub swc_long: Option<i32>,
    pub num_lengths: Option<u16>,
    pub normalized_power: Option<u16>,
    pub training_stress_score: Option<f64>,
    pub intensity_factor: Option<f64>,
    pub left_right_balance: Option<u16>,
    pub end_position_lat: Option<i32>,
    pub end_position_long: Option<i32>,
    pub avg_stroke_count: Option<f64>,
    pub avg_stroke_distance: Option<f64>,
    pub swim_stroke: Option<u8>,
    pub pool_length: Option<f64>,
    pub threshold_power: Option<u16>,
    pub pool_length_unit: Option<u8>,
    pub num_active_lengths: Option<u16>,
    pub total_work: Option<u32>,
    pub avg_altitude: Option<f64>,
    pub max_altitude: Option<f64>,
    pub gps_accuracy: Option<u8>,
    pub avg_grade: Option<f64>,
    pub avg_pos_grade: Option<f64>,
    pub avg_neg_grade: Option<f64>,
    pub max_pos_grade: Option<f64>,
    pub max_neg_grade: Option<f64>,
    pub avg_temperature: Option<i8>,
    pub max_temperature: Option<i8>,
    pub total_moving_time: Option<f64>,
    pub avg_pos_vertical_speed: Option<f64>,
    pub avg_neg_vertical_speed: Option<f64>,
    pub max_pos_vertical_speed: Option<f64>,
    pub max_neg_vertical_speed: Option<f64>,
    pub min_heart_rate: Option<u8>,
    pub time_in_hr_zone: Option<Vec<u32>>,
    pub time_in_speed_zone: Option<Vec<u32>>,
    pub time_in_cadence_zone: Option<Vec<u32>>,
    pub time_in_power_zone: Option<Vec<u32>>,
    pub avg_lap_time: Option<f64>,
    pub best_lap_index: Option<u16>,
    pub min_altitude: Option<f64>,
    pub player_score: Option<u16>,
    pub opponent_score: Option<u16>,
    pub opponent_name: Option<String>,
    pub stroke_count: Option<Vec<u16>>,
    pub zone_count: Option<Vec<u16>>,
    pub max_ball_speed: Option<f64>,
    pub avg_ball_speed: Option<f64>,
    pub avg_vertical_oscillation: Option<f64>,
    pub avg_stance_time_percent: Option<f64>,
    pub avg_stance_time: Option<f64>,
    pub avg_fractional_cadence: Option<f64>,
    pub max_fractional_cadence: Option<f64>,
    pub total_fractional_cycles: Option<f64>,
    pub avg_total_hemoglobin_conc: Option<Vec<u16>>,
    pub min_total_hemoglobin_conc: Option<Vec<u16>>,
    pub max_total_hemoglobin_conc: Option<Vec<u16>>,
    pub avg_saturated_hemoglobin_percent: Option<Vec<u16>>,
    pub min_saturated_hemoglobin_percent: Option<Vec<u16>>,
    pub max_saturated_hemoglobin_percent: Option<Vec<u16>>,
    pub avg_left_torque_effectiveness: Option<f64>,
    pub avg_right_torque_effectiveness: Option<f64>,
    pub avg_left_pedal_smoothness: Option<f64>,
    pub avg_right_pedal_smoothness: Option<f64>,
    pub avg_combined_pedal_smoothness: Option<f64>,
    pub sport_profile_name: Option<String>,
    pub sport_index: Option<u8>,
    pub time_standing: Option<f64>,
    pub stand_count: Option<u16>,
    pub avg_left_pco: Option<i8>,
    pub avg_right_pco: Option<i8>,
    pub avg_left_power_phase: Option<Vec<u8>>,
    pub avg_left_power_phase_peak: Option<Vec<u8>>,
    pub avg_right_power_phase: Option<Vec<u8>>,
    pub avg_right_power_phase_peak: Option<Vec<u8>>,
    pub avg_power_position: Option<Vec<u16>>,
    pub max_power_position: Option<Vec<u16>>,
    pub avg_cadence_position: Option<Vec<u8>>,
    pub max_cadence_position: Option<Vec<u8>>,
    pub enhanced_avg_speed: Option<f64>,
    pub enhanced_max_speed: Option<f64>,
    pub enhanced_avg_altitude: Option<f64>,
    pub enhanced_min_altitude: Option<f64>,
    pub enhanced_max_altitude: Option<f64>,
    pub avg_lev_motor_power: Option<u16>,
    pub max_lev_motor_power: Option<u16>,
    pub lev_battery_consumption: Option<f64>,
    pub avg_vertical_ratio: Option<f64>,
    pub avg_stance_time_balance: Option<f64>,
    pub avg_step_length: Option<f64>,
    pub total_anaerobic_training_effect: Option<f64>,
    pub avg_vam: Option<f64>,
    pub avg_depth: Option<f64>,
    pub max_depth: Option<f64>,
    pub surface_interval: Option<u32>,
    pub start_cns: Option<u8>,
    pub end_cns: Option<u8>,
    pub start_n2: Option<u16>,
    pub end_n2: Option<u16>,
    pub avg_respiration_rate: Option<u8>,
    pub max_respiration_rate: Option<u8>,
    pub min_respiration_rate: Option<u8>,
    pub min_temperature: Option<i8>,
    pub o2_toxicity: Option<u16>,
    pub dive_number: Option<u32>,
    pub training_load_peak: Option<f64>,
    pub enhanced_avg_respiration_rate: Option<f64>,
    pub enhanced_max_respiration_rate: Option<f64>,
    pub enhanced_min_respiration_rate: Option<f64>,
    pub total_grit: Option<f32>,
    pub total_flow: Option<f32>,
    pub jump_count: Option<u16>,
    pub avg_grit: Option<f32>,
    pub avg_flow: Option<f32>,
    pub avg_spo2: Option<u8>,
    pub avg_stress: Option<u8>,
    pub sdrr_hrv: Option<u8>,
    pub rmssd_hrv: Option<u8>,
    pub total_fractional_ascent: Option<f64>,
    pub total_fractional_descent: Option<f64>,
    pub avg_core_temperature: Option<f64>,
    pub min_core_temperature: Option<f64>,
    pub max_core_temperature: Option<f64>,
}
impl SessionMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            event: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            event_type: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            start_time: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            start_position_lat: match msg.data(3u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            start_position_long: match msg.data(4u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            sport: match msg.data(5u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            sub_sport: match msg.data(6u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            total_elapsed_time: match msg.data(7u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_timer_time: match msg.data(8u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_distance: match msg.data(9u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            total_cycles: match msg.data(10u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            total_calories: match msg.data(11u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_fat_calories: match msg.data(13u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_speed: match msg.data(14u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_speed: match msg.data(15u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_heart_rate: match msg.data(16u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            max_heart_rate: match msg.data(17u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_cadence: match msg.data(18u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            max_cadence: match msg.data(19u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_power: match msg.data(20u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            max_power: match msg.data(21u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_ascent: match msg.data(22u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_descent: match msg.data(23u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_training_effect: match msg.data(24u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            first_lap_index: match msg.data(25u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            num_laps: match msg.data(26u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            event_group: match msg.data(27u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            trigger: match msg.data(28u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            nec_lat: match msg.data(29u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            nec_long: match msg.data(30u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            swc_lat: match msg.data(31u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            swc_long: match msg.data(32u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            num_lengths: match msg.data(33u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            normalized_power: match msg.data(34u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            training_stress_score: match msg.data(35u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            intensity_factor: match msg.data(36u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            left_right_balance: match msg.data(37u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            end_position_lat: match msg.data(38u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            end_position_long: match msg.data(39u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            avg_stroke_count: match msg.data(41u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            avg_stroke_distance: match msg.data(42u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            swim_stroke: match msg.data(43u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            pool_length: match msg.data(44u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            threshold_power: match msg.data(45u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            pool_length_unit: match msg.data(46u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            num_active_lengths: match msg.data(47u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_work: match msg.data(48u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            avg_altitude: match msg.data(49u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            max_altitude: match msg.data(50u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            gps_accuracy: match msg.data(51u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_grade: match msg.data(52u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_pos_grade: match msg.data(53u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_neg_grade: match msg.data(54u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            max_pos_grade: match msg.data(55u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            max_neg_grade: match msg.data(56u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_temperature: match msg.data(57u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            max_temperature: match msg.data(58u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            total_moving_time: match msg.data(59u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_pos_vertical_speed: match msg.data(60u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_neg_vertical_speed: match msg.data(61u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_pos_vertical_speed: match msg.data(62u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_neg_vertical_speed: match msg.data(63u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            min_heart_rate: match msg.data(64u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            time_in_hr_zone: match msg.data(65u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_speed_zone: match msg.data(66u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_cadence_zone: match msg.data(67u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_power_zone: match msg.data(68u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_lap_time: match msg.data(69u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            best_lap_index: match msg.data(70u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            min_altitude: match msg.data(71u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            player_score: match msg.data(82u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            opponent_score: match msg.data(83u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            opponent_name: match msg.data(84u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            stroke_count: match msg.data(85u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            zone_count: match msg.data(86u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_ball_speed: match msg.data(87u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_ball_speed: match msg.data(88u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_vertical_oscillation: match msg.data(89u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            avg_stance_time_percent: match msg.data(90u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_stance_time: match msg.data(91u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            avg_fractional_cadence: match msg.data(92u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            max_fractional_cadence: match msg.data(93u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            total_fractional_cycles: match msg.data(94u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            avg_total_hemoglobin_conc: match msg.data(95u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            min_total_hemoglobin_conc: match msg.data(96u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_total_hemoglobin_conc: match msg.data(97u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_saturated_hemoglobin_percent: match msg.data(98u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            min_saturated_hemoglobin_percent: match msg.data(99u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_saturated_hemoglobin_percent: match msg.data(100u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_left_torque_effectiveness: match msg.data(101u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_right_torque_effectiveness: match msg.data(102u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_left_pedal_smoothness: match msg.data(103u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_right_pedal_smoothness: match msg.data(104u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_combined_pedal_smoothness: match msg.data(105u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            sport_profile_name: match msg.data(110u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            sport_index: match msg.data(111u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            time_standing: match msg.data(112u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            stand_count: match msg.data(113u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_left_pco: match msg.data(114u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            avg_right_pco: match msg.data(115u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            avg_left_power_phase: match msg.data(116u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_left_power_phase_peak: match msg.data(117u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_right_power_phase: match msg.data(118u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_right_power_phase_peak: match msg.data(119u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_power_position: match msg.data(120u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_power_position: match msg.data(121u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_cadence_position: match msg.data(122u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_cadence_position: match msg.data(123u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            enhanced_avg_speed: match msg.data(124u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            enhanced_max_speed: match msg.data(125u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            enhanced_avg_altitude: match msg.data(126u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            enhanced_min_altitude: match msg.data(127u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            enhanced_max_altitude: match msg.data(128u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            avg_lev_motor_power: match msg.data(129u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            max_lev_motor_power: match msg.data(130u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            lev_battery_consumption: match msg.data(131u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_vertical_ratio: match msg.data(132u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_stance_time_balance: match msg.data(133u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_step_length: match msg.data(134u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            total_anaerobic_training_effect: match msg.data(137u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            avg_vam: match msg.data(139u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_depth: match msg.data(140u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_depth: match msg.data(141u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            surface_interval: match msg.data(142u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            start_cns: match msg.data(143u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            end_cns: match msg.data(144u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            start_n2: match msg.data(145u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            end_n2: match msg.data(146u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_respiration_rate: match msg.data(147u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            max_respiration_rate: match msg.data(148u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            min_respiration_rate: match msg.data(149u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            min_temperature: match msg.data(150u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            o2_toxicity: match msg.data(155u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            dive_number: match msg.data(156u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            training_load_peak: match msg.data(168u8) {
                Some(Data::Sint32(v)) => Some(*v as f64 / 65536f64 - 0f64),
                _ => None,
            },
            enhanced_avg_respiration_rate: match msg.data(169u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            enhanced_max_respiration_rate: match msg.data(170u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            enhanced_min_respiration_rate: match msg.data(180u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            total_grit: match msg.data(181u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            total_flow: match msg.data(182u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            jump_count: match msg.data(183u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_grit: match msg.data(186u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            avg_flow: match msg.data(187u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            avg_spo2: match msg.data(194u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_stress: match msg.data(195u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            sdrr_hrv: match msg.data(197u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            rmssd_hrv: match msg.data(198u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            total_fractional_ascent: match msg.data(199u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            total_fractional_descent: match msg.data(200u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_core_temperature: match msg.data(208u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            min_core_temperature: match msg.data(209u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            max_core_temperature: match msg.data(210u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct LapMessage {
    pub message_index: Option<u16>,
    pub timestamp: Option<u32>,
    pub event: Option<u8>,
    pub event_type: Option<u8>,
    pub start_time: Option<u32>,
    pub start_position_lat: Option<i32>,
    pub start_position_long: Option<i32>,
    pub end_position_lat: Option<i32>,
    pub end_position_long: Option<i32>,
    pub total_elapsed_time: Option<f64>,
    pub total_timer_time: Option<f64>,
    pub total_distance: Option<f64>,
    pub total_cycles: Option<u32>,
    pub total_calories: Option<u16>,
    pub total_fat_calories: Option<u16>,
    pub avg_speed: Option<f64>,
    pub max_speed: Option<f64>,
    pub avg_heart_rate: Option<u8>,
    pub max_heart_rate: Option<u8>,
    pub avg_cadence: Option<u8>,
    pub max_cadence: Option<u8>,
    pub avg_power: Option<u16>,
    pub max_power: Option<u16>,
    pub total_ascent: Option<u16>,
    pub total_descent: Option<u16>,
    pub intensity: Option<u8>,
    pub lap_trigger: Option<u8>,
    pub sport: Option<u8>,
    pub event_group: Option<u8>,
    pub num_lengths: Option<u16>,
    pub normalized_power: Option<u16>,
    pub left_right_balance: Option<u16>,
    pub first_length_index: Option<u16>,
    pub avg_stroke_distance: Option<f64>,
    pub swim_stroke: Option<u8>,
    pub sub_sport: Option<u8>,
    pub num_active_lengths: Option<u16>,
    pub total_work: Option<u32>,
    pub avg_altitude: Option<f64>,
    pub max_altitude: Option<f64>,
    pub gps_accuracy: Option<u8>,
    pub avg_grade: Option<f64>,
    pub avg_pos_grade: Option<f64>,
    pub avg_neg_grade: Option<f64>,
    pub max_pos_grade: Option<f64>,
    pub max_neg_grade: Option<f64>,
    pub avg_temperature: Option<i8>,
    pub max_temperature: Option<i8>,
    pub total_moving_time: Option<f64>,
    pub avg_pos_vertical_speed: Option<f64>,
    pub avg_neg_vertical_speed: Option<f64>,
    pub max_pos_vertical_speed: Option<f64>,
    pub max_neg_vertical_speed: Option<f64>,
    pub time_in_hr_zone: Option<Vec<u32>>,
    pub time_in_speed_zone: Option<Vec<u32>>,
    pub time_in_cadence_zone: Option<Vec<u32>>,
    pub time_in_power_zone: Option<Vec<u32>>,
    pub repetition_num: Option<u16>,
    pub min_altitude: Option<f64>,
    pub min_heart_rate: Option<u8>,
    pub wkt_step_index: Option<u16>,
    pub opponent_score: Option<u16>,
    pub stroke_count: Option<Vec<u16>>,
    pub zone_count: Option<Vec<u16>>,
    pub avg_vertical_oscillation: Option<f64>,
    pub avg_stance_time_percent: Option<f64>,
    pub avg_stance_time: Option<f64>,
    pub avg_fractional_cadence: Option<f64>,
    pub max_fractional_cadence: Option<f64>,
    pub total_fractional_cycles: Option<f64>,
    pub player_score: Option<u16>,
    pub avg_total_hemoglobin_conc: Option<Vec<u16>>,
    pub min_total_hemoglobin_conc: Option<Vec<u16>>,
    pub max_total_hemoglobin_conc: Option<Vec<u16>>,
    pub avg_saturated_hemoglobin_percent: Option<Vec<u16>>,
    pub min_saturated_hemoglobin_percent: Option<Vec<u16>>,
    pub max_saturated_hemoglobin_percent: Option<Vec<u16>>,
    pub avg_left_torque_effectiveness: Option<f64>,
    pub avg_right_torque_effectiveness: Option<f64>,
    pub avg_left_pedal_smoothness: Option<f64>,
    pub avg_right_pedal_smoothness: Option<f64>,
    pub avg_combined_pedal_smoothness: Option<f64>,
    pub time_standing: Option<f64>,
    pub stand_count: Option<u16>,
    pub avg_left_pco: Option<i8>,
    pub avg_right_pco: Option<i8>,
    pub avg_left_power_phase: Option<Vec<u8>>,
    pub avg_left_power_phase_peak: Option<Vec<u8>>,
    pub avg_right_power_phase: Option<Vec<u8>>,
    pub avg_right_power_phase_peak: Option<Vec<u8>>,
    pub avg_power_position: Option<Vec<u16>>,
    pub max_power_position: Option<Vec<u16>>,
    pub avg_cadence_position: Option<Vec<u8>>,
    pub max_cadence_position: Option<Vec<u8>>,
    pub enhanced_avg_speed: Option<f64>,
    pub enhanced_max_speed: Option<f64>,
    pub enhanced_avg_altitude: Option<f64>,
    pub enhanced_min_altitude: Option<f64>,
    pub enhanced_max_altitude: Option<f64>,
    pub avg_lev_motor_power: Option<u16>,
    pub max_lev_motor_power: Option<u16>,
    pub lev_battery_consumption: Option<f64>,
    pub avg_vertical_ratio: Option<f64>,
    pub avg_stance_time_balance: Option<f64>,
    pub avg_step_length: Option<f64>,
    pub avg_vam: Option<f64>,
    pub avg_depth: Option<f64>,
    pub max_depth: Option<f64>,
    pub min_temperature: Option<i8>,
    pub enhanced_avg_respiration_rate: Option<f64>,
    pub enhanced_max_respiration_rate: Option<f64>,
    pub avg_respiration_rate: Option<u8>,
    pub max_respiration_rate: Option<u8>,
    pub total_grit: Option<f32>,
    pub total_flow: Option<f32>,
    pub jump_count: Option<u16>,
    pub avg_grit: Option<f32>,
    pub avg_flow: Option<f32>,
    pub total_fractional_ascent: Option<f64>,
    pub total_fractional_descent: Option<f64>,
    pub avg_core_temperature: Option<f64>,
    pub min_core_temperature: Option<f64>,
    pub max_core_temperature: Option<f64>,
}
impl LapMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            event: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            event_type: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            start_time: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            start_position_lat: match msg.data(3u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            start_position_long: match msg.data(4u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            end_position_lat: match msg.data(5u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            end_position_long: match msg.data(6u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            total_elapsed_time: match msg.data(7u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_timer_time: match msg.data(8u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_distance: match msg.data(9u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            total_cycles: match msg.data(10u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            total_calories: match msg.data(11u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_fat_calories: match msg.data(12u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_speed: match msg.data(13u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_speed: match msg.data(14u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_heart_rate: match msg.data(15u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            max_heart_rate: match msg.data(16u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_cadence: match msg.data(17u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            max_cadence: match msg.data(18u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_power: match msg.data(19u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            max_power: match msg.data(20u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_ascent: match msg.data(21u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_descent: match msg.data(22u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            intensity: match msg.data(23u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            lap_trigger: match msg.data(24u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            sport: match msg.data(25u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            event_group: match msg.data(26u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            num_lengths: match msg.data(32u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            normalized_power: match msg.data(33u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            left_right_balance: match msg.data(34u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            first_length_index: match msg.data(35u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_stroke_distance: match msg.data(37u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            swim_stroke: match msg.data(38u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            sub_sport: match msg.data(39u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            num_active_lengths: match msg.data(40u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_work: match msg.data(41u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            avg_altitude: match msg.data(42u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            max_altitude: match msg.data(43u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            gps_accuracy: match msg.data(44u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_grade: match msg.data(45u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_pos_grade: match msg.data(46u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_neg_grade: match msg.data(47u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            max_pos_grade: match msg.data(48u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            max_neg_grade: match msg.data(49u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_temperature: match msg.data(50u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            max_temperature: match msg.data(51u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            total_moving_time: match msg.data(52u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_pos_vertical_speed: match msg.data(53u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_neg_vertical_speed: match msg.data(54u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_pos_vertical_speed: match msg.data(55u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_neg_vertical_speed: match msg.data(56u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            time_in_hr_zone: match msg.data(57u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_speed_zone: match msg.data(58u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_cadence_zone: match msg.data(59u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_power_zone: match msg.data(60u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            repetition_num: match msg.data(61u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            min_altitude: match msg.data(62u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            min_heart_rate: match msg.data(63u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            wkt_step_index: match msg.data(71u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            opponent_score: match msg.data(74u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            stroke_count: match msg.data(75u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            zone_count: match msg.data(76u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_vertical_oscillation: match msg.data(77u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            avg_stance_time_percent: match msg.data(78u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_stance_time: match msg.data(79u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            avg_fractional_cadence: match msg.data(80u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            max_fractional_cadence: match msg.data(81u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            total_fractional_cycles: match msg.data(82u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            player_score: match msg.data(83u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_total_hemoglobin_conc: match msg.data(84u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            min_total_hemoglobin_conc: match msg.data(85u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_total_hemoglobin_conc: match msg.data(86u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_saturated_hemoglobin_percent: match msg.data(87u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            min_saturated_hemoglobin_percent: match msg.data(88u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_saturated_hemoglobin_percent: match msg.data(89u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_left_torque_effectiveness: match msg.data(91u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_right_torque_effectiveness: match msg.data(92u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_left_pedal_smoothness: match msg.data(93u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_right_pedal_smoothness: match msg.data(94u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_combined_pedal_smoothness: match msg.data(95u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            time_standing: match msg.data(98u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            stand_count: match msg.data(99u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_left_pco: match msg.data(100u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            avg_right_pco: match msg.data(101u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            avg_left_power_phase: match msg.data(102u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_left_power_phase_peak: match msg.data(103u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_right_power_phase: match msg.data(104u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_right_power_phase_peak: match msg.data(105u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_power_position: match msg.data(106u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_power_position: match msg.data(107u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_cadence_position: match msg.data(108u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_cadence_position: match msg.data(109u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            enhanced_avg_speed: match msg.data(110u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            enhanced_max_speed: match msg.data(111u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            enhanced_avg_altitude: match msg.data(112u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            enhanced_min_altitude: match msg.data(113u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            enhanced_max_altitude: match msg.data(114u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            avg_lev_motor_power: match msg.data(115u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            max_lev_motor_power: match msg.data(116u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            lev_battery_consumption: match msg.data(117u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_vertical_ratio: match msg.data(118u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_stance_time_balance: match msg.data(119u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_step_length: match msg.data(120u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            avg_vam: match msg.data(121u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_depth: match msg.data(122u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_depth: match msg.data(123u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            min_temperature: match msg.data(124u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            enhanced_avg_respiration_rate: match msg.data(136u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            enhanced_max_respiration_rate: match msg.data(137u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_respiration_rate: match msg.data(147u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            max_respiration_rate: match msg.data(148u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            total_grit: match msg.data(149u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            total_flow: match msg.data(150u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            jump_count: match msg.data(151u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_grit: match msg.data(153u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            avg_flow: match msg.data(154u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            total_fractional_ascent: match msg.data(156u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            total_fractional_descent: match msg.data(157u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_core_temperature: match msg.data(158u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            min_core_temperature: match msg.data(159u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            max_core_temperature: match msg.data(160u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct LengthMessage {
    pub message_index: Option<u16>,
    pub timestamp: Option<u32>,
    pub event: Option<u8>,
    pub event_type: Option<u8>,
    pub start_time: Option<u32>,
    pub total_elapsed_time: Option<f64>,
    pub total_timer_time: Option<f64>,
    pub total_strokes: Option<u16>,
    pub avg_speed: Option<f64>,
    pub swim_stroke: Option<u8>,
    pub avg_swimming_cadence: Option<u8>,
    pub event_group: Option<u8>,
    pub total_calories: Option<u16>,
    pub length_type: Option<u8>,
    pub player_score: Option<u16>,
    pub opponent_score: Option<u16>,
    pub stroke_count: Option<Vec<u16>>,
    pub zone_count: Option<Vec<u16>>,
    pub enhanced_avg_respiration_rate: Option<f64>,
    pub enhanced_max_respiration_rate: Option<f64>,
    pub avg_respiration_rate: Option<u8>,
    pub max_respiration_rate: Option<u8>,
}
impl LengthMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            event: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            event_type: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            start_time: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            total_elapsed_time: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_timer_time: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_strokes: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_speed: match msg.data(6u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            swim_stroke: match msg.data(7u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            avg_swimming_cadence: match msg.data(9u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            event_group: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            total_calories: match msg.data(11u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            length_type: match msg.data(12u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            player_score: match msg.data(18u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            opponent_score: match msg.data(19u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            stroke_count: match msg.data(20u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            zone_count: match msg.data(21u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            enhanced_avg_respiration_rate: match msg.data(22u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            enhanced_max_respiration_rate: match msg.data(23u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_respiration_rate: match msg.data(24u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            max_respiration_rate: match msg.data(25u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct RecordMessage {
    pub timestamp: Option<u32>,
    pub position_lat: Option<i32>,
    pub position_long: Option<i32>,
    pub altitude: Option<f64>,
    pub heart_rate: Option<u8>,
    pub cadence: Option<u8>,
    pub distance: Option<f64>,
    pub speed: Option<f64>,
    pub power: Option<u16>,
    pub compressed_speed_distance: Option<Vec<u8>>,
    pub grade: Option<f64>,
    pub resistance: Option<u8>,
    pub time_from_course: Option<f64>,
    pub cycle_length: Option<f64>,
    pub temperature: Option<i8>,
    pub speed_1s: Option<Vec<u8>>,
    pub cycles: Option<u8>,
    pub total_cycles: Option<u32>,
    pub compressed_accumulated_power: Option<u16>,
    pub accumulated_power: Option<u32>,
    pub left_right_balance: Option<u8>,
    pub gps_accuracy: Option<u8>,
    pub vertical_speed: Option<f64>,
    pub calories: Option<u16>,
    pub vertical_oscillation: Option<f64>,
    pub stance_time_percent: Option<f64>,
    pub stance_time: Option<f64>,
    pub activity_type: Option<u8>,
    pub left_torque_effectiveness: Option<f64>,
    pub right_torque_effectiveness: Option<f64>,
    pub left_pedal_smoothness: Option<f64>,
    pub right_pedal_smoothness: Option<f64>,
    pub combined_pedal_smoothness: Option<f64>,
    pub time128: Option<f64>,
    pub stroke_type: Option<u8>,
    pub zone: Option<u8>,
    pub ball_speed: Option<f64>,
    pub cadence256: Option<f64>,
    pub fractional_cadence: Option<f64>,
    pub total_hemoglobin_conc: Option<f64>,
    pub total_hemoglobin_conc_min: Option<f64>,
    pub total_hemoglobin_conc_max: Option<f64>,
    pub saturated_hemoglobin_percent: Option<f64>,
    pub saturated_hemoglobin_percent_min: Option<f64>,
    pub saturated_hemoglobin_percent_max: Option<f64>,
    pub device_index: Option<u8>,
    pub left_pco: Option<i8>,
    pub right_pco: Option<i8>,
    pub left_power_phase: Option<Vec<u8>>,
    pub left_power_phase_peak: Option<Vec<u8>>,
    pub right_power_phase: Option<Vec<u8>>,
    pub right_power_phase_peak: Option<Vec<u8>>,
    pub enhanced_speed: Option<f64>,
    pub enhanced_altitude: Option<f64>,
    pub battery_soc: Option<f64>,
    pub motor_power: Option<u16>,
    pub vertical_ratio: Option<f64>,
    pub stance_time_balance: Option<f64>,
    pub step_length: Option<f64>,
    pub cycle_length16: Option<f64>,
    pub absolute_pressure: Option<u32>,
    pub depth: Option<f64>,
    pub next_stop_depth: Option<f64>,
    pub next_stop_time: Option<u32>,
    pub time_to_surface: Option<u32>,
    pub ndl_time: Option<u32>,
    pub cns_load: Option<u8>,
    pub n2_load: Option<u16>,
    pub respiration_rate: Option<u8>,
    pub enhanced_respiration_rate: Option<f64>,
    pub grit: Option<f32>,
    pub flow: Option<f32>,
    pub current_stress: Option<f64>,
    pub ebike_travel_range: Option<u16>,
    pub ebike_battery_level: Option<u8>,
    pub ebike_assist_mode: Option<u8>,
    pub ebike_assist_level_percent: Option<u8>,
    pub air_time_remaining: Option<u32>,
    pub pressure_sac: Option<f64>,
    pub volume_sac: Option<f64>,
    pub rmv: Option<f64>,
    pub ascent_rate: Option<f64>,
    pub po2: Option<f64>,
    pub core_temperature: Option<f64>,
}
impl RecordMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            position_lat: match msg.data(0u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            position_long: match msg.data(1u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            altitude: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            heart_rate: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            cadence: match msg.data(4u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            distance: match msg.data(5u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            speed: match msg.data(6u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            power: match msg.data(7u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            compressed_speed_distance: match msg.data(8u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
            grade: match msg.data(9u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            resistance: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            time_from_course: match msg.data(11u8) {
                Some(Data::Sint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            cycle_length: match msg.data(12u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            temperature: match msg.data(13u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            speed_1s: match msg.data(17u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            cycles: match msg.data(18u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            total_cycles: match msg.data(19u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            compressed_accumulated_power: match msg.data(28u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            accumulated_power: match msg.data(29u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            left_right_balance: match msg.data(30u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            gps_accuracy: match msg.data(31u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            vertical_speed: match msg.data(32u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            calories: match msg.data(33u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            vertical_oscillation: match msg.data(39u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            stance_time_percent: match msg.data(40u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            stance_time: match msg.data(41u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            activity_type: match msg.data(42u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            left_torque_effectiveness: match msg.data(43u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            right_torque_effectiveness: match msg.data(44u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            left_pedal_smoothness: match msg.data(45u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            right_pedal_smoothness: match msg.data(46u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            combined_pedal_smoothness: match msg.data(47u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            time128: match msg.data(48u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            stroke_type: match msg.data(49u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            zone: match msg.data(50u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            ball_speed: match msg.data(51u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            cadence256: match msg.data(52u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 256f64 - 0f64),
                _ => None,
            },
            fractional_cadence: match msg.data(53u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            total_hemoglobin_conc: match msg.data(54u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            total_hemoglobin_conc_min: match msg.data(55u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            total_hemoglobin_conc_max: match msg.data(56u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            saturated_hemoglobin_percent: match msg.data(57u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            saturated_hemoglobin_percent_min: match msg.data(58u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            saturated_hemoglobin_percent_max: match msg.data(59u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            device_index: match msg.data(62u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            left_pco: match msg.data(67u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            right_pco: match msg.data(68u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            left_power_phase: match msg.data(69u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            left_power_phase_peak: match msg.data(70u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            right_power_phase: match msg.data(71u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            right_power_phase_peak: match msg.data(72u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            enhanced_speed: match msg.data(73u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            enhanced_altitude: match msg.data(78u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            battery_soc: match msg.data(81u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            motor_power: match msg.data(82u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            vertical_ratio: match msg.data(83u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            stance_time_balance: match msg.data(84u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            step_length: match msg.data(85u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            cycle_length16: match msg.data(87u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            absolute_pressure: match msg.data(91u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            depth: match msg.data(92u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            next_stop_depth: match msg.data(93u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            next_stop_time: match msg.data(94u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            time_to_surface: match msg.data(95u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            ndl_time: match msg.data(96u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            cns_load: match msg.data(97u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            n2_load: match msg.data(98u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            respiration_rate: match msg.data(99u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            enhanced_respiration_rate: match msg.data(108u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            grit: match msg.data(114u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            flow: match msg.data(115u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            current_stress: match msg.data(116u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            ebike_travel_range: match msg.data(117u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            ebike_battery_level: match msg.data(118u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            ebike_assist_mode: match msg.data(119u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            ebike_assist_level_percent: match msg.data(120u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            air_time_remaining: match msg.data(123u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            pressure_sac: match msg.data(124u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            volume_sac: match msg.data(125u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            rmv: match msg.data(126u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            ascent_rate: match msg.data(127u8) {
                Some(Data::Sint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            po2: match msg.data(129u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            core_temperature: match msg.data(139u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct EventMessage {
    pub timestamp: Option<u32>,
    pub event: Option<u8>,
    pub event_type: Option<u8>,
    pub data16: Option<u16>,
    pub data: Option<u32>,
    pub event_group: Option<u8>,
    pub score: Option<u16>,
    pub opponent_score: Option<u16>,
    pub front_gear_num: Option<u8>,
    pub front_gear: Option<u8>,
    pub rear_gear_num: Option<u8>,
    pub rear_gear: Option<u8>,
    pub device_index: Option<u8>,
    pub activity_type: Option<u8>,
    pub start_timestamp: Option<u32>,
    pub radar_threat_level_max: Option<u8>,
    pub radar_threat_count: Option<u8>,
    pub radar_threat_avg_approach_speed: Option<f64>,
    pub radar_threat_max_approach_speed: Option<f64>,
}
impl EventMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            event: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            event_type: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            data16: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            data: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            event_group: match msg.data(4u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            score: match msg.data(7u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            opponent_score: match msg.data(8u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            front_gear_num: match msg.data(9u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            front_gear: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            rear_gear_num: match msg.data(11u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            rear_gear: match msg.data(12u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            device_index: match msg.data(13u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            activity_type: match msg.data(14u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            start_timestamp: match msg.data(15u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            radar_threat_level_max: match msg.data(21u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            radar_threat_count: match msg.data(22u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            radar_threat_avg_approach_speed: match msg.data(23u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            radar_threat_max_approach_speed: match msg.data(24u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct DeviceInfoMessage {
    pub timestamp: Option<u32>,
    pub device_index: Option<u8>,
    pub device_type: Option<u8>,
    pub manufacturer: Option<u16>,
    pub serial_number: Option<u32>,
    pub product: Option<u16>,
    pub software_version: Option<f64>,
    pub hardware_version: Option<u8>,
    pub cum_operating_time: Option<u32>,
    pub battery_voltage: Option<f64>,
    pub battery_status: Option<u8>,
    pub sensor_position: Option<u8>,
    pub descriptor: Option<String>,
    pub ant_transmission_type: Option<u8>,
    pub ant_device_number: Option<u16>,
    pub ant_network: Option<u8>,
    pub source_type: Option<u8>,
    pub product_name: Option<String>,
    pub battery_level: Option<u8>,
}
impl DeviceInfoMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            device_index: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            device_type: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            manufacturer: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            serial_number: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            product: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            software_version: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            hardware_version: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            cum_operating_time: match msg.data(7u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            battery_voltage: match msg.data(10u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 256f64 - 0f64),
                _ => None,
            },
            battery_status: match msg.data(11u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            sensor_position: match msg.data(18u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            descriptor: match msg.data(19u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            ant_transmission_type: match msg.data(20u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            ant_device_number: match msg.data(21u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            ant_network: match msg.data(22u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            source_type: match msg.data(25u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            product_name: match msg.data(27u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            battery_level: match msg.data(32u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct DeviceAuxBatteryInfoMessage {
    pub timestamp: Option<u32>,
    pub device_index: Option<u8>,
    pub battery_voltage: Option<f64>,
    pub battery_status: Option<u8>,
    pub battery_identifier: Option<u8>,
}
impl DeviceAuxBatteryInfoMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            device_index: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            battery_voltage: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 256f64 - 0f64),
                _ => None,
            },
            battery_status: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            battery_identifier: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct TrainingFileMessage {
    pub timestamp: Option<u32>,
    pub type_: Option<u8>,
    pub manufacturer: Option<u16>,
    pub product: Option<u16>,
    pub serial_number: Option<u32>,
    pub time_created: Option<u32>,
}
impl TrainingFileMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            type_: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            manufacturer: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            product: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            serial_number: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            time_created: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct WeatherConditionsMessage {
    pub timestamp: Option<u32>,
    pub weather_report: Option<u8>,
    pub temperature: Option<i8>,
    pub condition: Option<u8>,
    pub wind_direction: Option<u16>,
    pub wind_speed: Option<f64>,
    pub precipitation_probability: Option<u8>,
    pub temperature_feels_like: Option<i8>,
    pub relative_humidity: Option<u8>,
    pub location: Option<String>,
    pub observed_at_time: Option<u32>,
    pub observed_location_lat: Option<i32>,
    pub observed_location_long: Option<i32>,
    pub day_of_week: Option<u8>,
    pub high_temperature: Option<i8>,
    pub low_temperature: Option<i8>,
}
impl WeatherConditionsMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            weather_report: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            temperature: match msg.data(1u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            condition: match msg.data(2u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            wind_direction: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            wind_speed: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            precipitation_probability: match msg.data(5u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            temperature_feels_like: match msg.data(6u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            relative_humidity: match msg.data(7u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            location: match msg.data(8u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            observed_at_time: match msg.data(9u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            observed_location_lat: match msg.data(10u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            observed_location_long: match msg.data(11u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            day_of_week: match msg.data(12u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            high_temperature: match msg.data(13u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            low_temperature: match msg.data(14u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct WeatherAlertMessage {
    pub timestamp: Option<u32>,
    pub report_id: Option<String>,
    pub issue_time: Option<u32>,
    pub expire_time: Option<u32>,
    pub severity: Option<u8>,
    pub type_: Option<u8>,
}
impl WeatherAlertMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            report_id: match msg.data(0u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            issue_time: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            expire_time: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            severity: match msg.data(3u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            type_: match msg.data(4u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct GpsMetadataMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub position_lat: Option<i32>,
    pub position_long: Option<i32>,
    pub enhanced_altitude: Option<f64>,
    pub enhanced_speed: Option<f64>,
    pub heading: Option<f64>,
    pub utc_timestamp: Option<u32>,
    pub velocity: Option<Vec<i16>>,
}
impl GpsMetadataMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            position_lat: match msg.data(1u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            position_long: match msg.data(2u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            enhanced_altitude: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            enhanced_speed: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            heading: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            utc_timestamp: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            velocity: match msg.data(7u8) {
                Some(Data::Sint16Array(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct CameraEventMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub camera_event_type: Option<u8>,
    pub camera_file_uuid: Option<String>,
    pub camera_orientation: Option<u8>,
}
impl CameraEventMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            camera_event_type: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            camera_file_uuid: match msg.data(2u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            camera_orientation: match msg.data(3u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct GyroscopeDataMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub sample_time_offset: Option<Vec<u16>>,
    pub gyro_x: Option<Vec<u16>>,
    pub gyro_y: Option<Vec<u16>>,
    pub gyro_z: Option<Vec<u16>>,
    pub calibrated_gyro_x: Option<Vec<f32>>,
    pub calibrated_gyro_y: Option<Vec<f32>>,
    pub calibrated_gyro_z: Option<Vec<f32>>,
}
impl GyroscopeDataMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sample_time_offset: match msg.data(1u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            gyro_x: match msg.data(2u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            gyro_y: match msg.data(3u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            gyro_z: match msg.data(4u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            calibrated_gyro_x: match msg.data(5u8) {
                Some(Data::Float32Array(v)) => Some(v.clone()),
                _ => None,
            },
            calibrated_gyro_y: match msg.data(6u8) {
                Some(Data::Float32Array(v)) => Some(v.clone()),
                _ => None,
            },
            calibrated_gyro_z: match msg.data(7u8) {
                Some(Data::Float32Array(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct AccelerometerDataMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub sample_time_offset: Option<Vec<u16>>,
    pub accel_x: Option<Vec<u16>>,
    pub accel_y: Option<Vec<u16>>,
    pub accel_z: Option<Vec<u16>>,
    pub calibrated_accel_x: Option<Vec<f32>>,
    pub calibrated_accel_y: Option<Vec<f32>>,
    pub calibrated_accel_z: Option<Vec<f32>>,
    pub compressed_calibrated_accel_x: Option<Vec<i16>>,
    pub compressed_calibrated_accel_y: Option<Vec<i16>>,
    pub compressed_calibrated_accel_z: Option<Vec<i16>>,
}
impl AccelerometerDataMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sample_time_offset: match msg.data(1u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            accel_x: match msg.data(2u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            accel_y: match msg.data(3u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            accel_z: match msg.data(4u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            calibrated_accel_x: match msg.data(5u8) {
                Some(Data::Float32Array(v)) => Some(v.clone()),
                _ => None,
            },
            calibrated_accel_y: match msg.data(6u8) {
                Some(Data::Float32Array(v)) => Some(v.clone()),
                _ => None,
            },
            calibrated_accel_z: match msg.data(7u8) {
                Some(Data::Float32Array(v)) => Some(v.clone()),
                _ => None,
            },
            compressed_calibrated_accel_x: match msg.data(8u8) {
                Some(Data::Sint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            compressed_calibrated_accel_y: match msg.data(9u8) {
                Some(Data::Sint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            compressed_calibrated_accel_z: match msg.data(10u8) {
                Some(Data::Sint16Array(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct MagnetometerDataMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub sample_time_offset: Option<Vec<u16>>,
    pub mag_x: Option<Vec<u16>>,
    pub mag_y: Option<Vec<u16>>,
    pub mag_z: Option<Vec<u16>>,
    pub calibrated_mag_x: Option<Vec<f32>>,
    pub calibrated_mag_y: Option<Vec<f32>>,
    pub calibrated_mag_z: Option<Vec<f32>>,
}
impl MagnetometerDataMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sample_time_offset: match msg.data(1u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            mag_x: match msg.data(2u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            mag_y: match msg.data(3u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            mag_z: match msg.data(4u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            calibrated_mag_x: match msg.data(5u8) {
                Some(Data::Float32Array(v)) => Some(v.clone()),
                _ => None,
            },
            calibrated_mag_y: match msg.data(6u8) {
                Some(Data::Float32Array(v)) => Some(v.clone()),
                _ => None,
            },
            calibrated_mag_z: match msg.data(7u8) {
                Some(Data::Float32Array(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct BarometerDataMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub sample_time_offset: Option<Vec<u16>>,
    pub baro_pres: Option<Vec<u32>>,
}
impl BarometerDataMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sample_time_offset: match msg.data(1u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            baro_pres: match msg.data(2u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ThreeDSensorCalibrationMessage {
    pub timestamp: Option<u32>,
    pub sensor_type: Option<u8>,
    pub calibration_factor: Option<u32>,
    pub calibration_divisor: Option<u32>,
    pub level_shift: Option<u32>,
    pub offset_cal: Option<Vec<i32>>,
    pub orientation_matrix: Option<Vec<i32>>,
}
impl ThreeDSensorCalibrationMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            sensor_type: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            calibration_factor: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            calibration_divisor: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            level_shift: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            offset_cal: match msg.data(4u8) {
                Some(Data::Sint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            orientation_matrix: match msg.data(5u8) {
                Some(Data::Sint32Array(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct OneDSensorCalibrationMessage {
    pub timestamp: Option<u32>,
    pub sensor_type: Option<u8>,
    pub calibration_factor: Option<u32>,
    pub calibration_divisor: Option<u32>,
    pub level_shift: Option<u32>,
    pub offset_cal: Option<i32>,
}
impl OneDSensorCalibrationMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            sensor_type: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            calibration_factor: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            calibration_divisor: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            level_shift: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            offset_cal: match msg.data(4u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct VideoFrameMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub frame_number: Option<u32>,
}
impl VideoFrameMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            frame_number: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ObdiiDataMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub time_offset: Option<Vec<u16>>,
    pub pid: Option<u8>,
    pub raw_data: Option<Vec<u8>>,
    pub pid_data_size: Option<Vec<u8>>,
    pub system_time: Option<Vec<u32>>,
    pub start_timestamp: Option<u32>,
    pub start_timestamp_ms: Option<u16>,
}
impl ObdiiDataMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            time_offset: match msg.data(1u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            pid: match msg.data(2u8) {
                Some(Data::Byte(v)) => Some(*v),
                _ => None,
            },
            raw_data: match msg.data(3u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
            pid_data_size: match msg.data(4u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            system_time: match msg.data(5u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            start_timestamp: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            start_timestamp_ms: match msg.data(7u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct NmeaSentenceMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub sentence: Option<String>,
}
impl NmeaSentenceMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sentence: match msg.data(1u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct AviationAttitudeMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub system_time: Option<Vec<u32>>,
    pub pitch: Option<Vec<i16>>,
    pub roll: Option<Vec<i16>>,
    pub accel_lateral: Option<Vec<i16>>,
    pub accel_normal: Option<Vec<i16>>,
    pub turn_rate: Option<Vec<i16>>,
    pub stage: Option<Vec<u8>>,
    pub attitude_stage_complete: Option<Vec<u8>>,
    pub track: Option<Vec<u16>>,
    pub validity: Option<Vec<u16>>,
}
impl AviationAttitudeMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            system_time: match msg.data(1u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            pitch: match msg.data(2u8) {
                Some(Data::Sint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            roll: match msg.data(3u8) {
                Some(Data::Sint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            accel_lateral: match msg.data(4u8) {
                Some(Data::Sint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            accel_normal: match msg.data(5u8) {
                Some(Data::Sint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            turn_rate: match msg.data(6u8) {
                Some(Data::Sint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            stage: match msg.data(7u8) {
                Some(Data::EnumArray(v)) => Some(v.clone()),
                _ => None,
            },
            attitude_stage_complete: match msg.data(8u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            track: match msg.data(9u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            validity: match msg.data(10u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct VideoMessage {
    pub url: Option<String>,
    pub hosting_provider: Option<String>,
    pub duration: Option<u32>,
}
impl VideoMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            url: match msg.data(0u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            hosting_provider: match msg.data(1u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            duration: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct VideoTitleMessage {
    pub message_index: Option<u16>,
    pub message_count: Option<u16>,
    pub text: Option<String>,
}
impl VideoTitleMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            message_count: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            text: match msg.data(1u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct VideoDescriptionMessage {
    pub message_index: Option<u16>,
    pub message_count: Option<u16>,
    pub text: Option<String>,
}
impl VideoDescriptionMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            message_count: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            text: match msg.data(1u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct VideoClipMessage {
    pub clip_number: Option<u16>,
    pub start_timestamp: Option<u32>,
    pub start_timestamp_ms: Option<u16>,
    pub end_timestamp: Option<u32>,
    pub end_timestamp_ms: Option<u16>,
    pub clip_start: Option<u32>,
    pub clip_end: Option<u32>,
}
impl VideoClipMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            clip_number: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            start_timestamp: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            start_timestamp_ms: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            end_timestamp: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            end_timestamp_ms: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            clip_start: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            clip_end: match msg.data(7u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SetMessage {
    pub timestamp: Option<u32>,
    pub duration: Option<f64>,
    pub repetitions: Option<u16>,
    pub weight: Option<f64>,
    pub set_type: Option<u8>,
    pub start_time: Option<u32>,
    pub category: Option<Vec<u16>>,
    pub category_subtype: Option<Vec<u16>>,
    pub weight_display_unit: Option<u16>,
    pub message_index: Option<u16>,
    pub wkt_step_index: Option<u16>,
}
impl SetMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(254u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            duration: match msg.data(0u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            repetitions: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            weight: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 16f64 - 0f64),
                _ => None,
            },
            set_type: match msg.data(5u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            start_time: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            category: match msg.data(7u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            category_subtype: match msg.data(8u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            weight_display_unit: match msg.data(9u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            message_index: match msg.data(10u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            wkt_step_index: match msg.data(11u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct JumpMessage {
    pub timestamp: Option<u32>,
    pub distance: Option<f32>,
    pub height: Option<f32>,
    pub rotations: Option<u8>,
    pub hang_time: Option<f32>,
    pub score: Option<f32>,
    pub position_lat: Option<i32>,
    pub position_long: Option<i32>,
    pub speed: Option<f64>,
    pub enhanced_speed: Option<f64>,
}
impl JumpMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            distance: match msg.data(0u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            height: match msg.data(1u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            rotations: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            hang_time: match msg.data(3u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            score: match msg.data(4u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            position_lat: match msg.data(5u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            position_long: match msg.data(6u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            speed: match msg.data(7u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            enhanced_speed: match msg.data(8u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SplitMessage {
    pub message_index: Option<u16>,
    pub split_type: Option<u8>,
    pub total_elapsed_time: Option<f64>,
    pub total_timer_time: Option<f64>,
    pub total_distance: Option<f64>,
    pub avg_speed: Option<f64>,
    pub start_time: Option<u32>,
    pub total_ascent: Option<u16>,
    pub total_descent: Option<u16>,
    pub start_position_lat: Option<i32>,
    pub start_position_long: Option<i32>,
    pub end_position_lat: Option<i32>,
    pub end_position_long: Option<i32>,
    pub max_speed: Option<f64>,
    pub avg_vert_speed: Option<f64>,
    pub end_time: Option<u32>,
    pub total_calories: Option<u32>,
    pub start_elevation: Option<f64>,
    pub total_moving_time: Option<f64>,
}
impl SplitMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            split_type: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            total_elapsed_time: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_timer_time: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_distance: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_speed: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            start_time: match msg.data(9u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            total_ascent: match msg.data(13u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_descent: match msg.data(14u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            start_position_lat: match msg.data(21u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            start_position_long: match msg.data(22u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            end_position_lat: match msg.data(23u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            end_position_long: match msg.data(24u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            max_speed: match msg.data(25u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_vert_speed: match msg.data(26u8) {
                Some(Data::Sint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            end_time: match msg.data(27u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            total_calories: match msg.data(28u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            start_elevation: match msg.data(74u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            total_moving_time: match msg.data(110u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SplitSummaryMessage {
    pub message_index: Option<u16>,
    pub split_type: Option<u8>,
    pub num_splits: Option<u16>,
    pub total_timer_time: Option<f64>,
    pub total_distance: Option<f64>,
    pub avg_speed: Option<f64>,
    pub max_speed: Option<f64>,
    pub total_ascent: Option<u16>,
    pub total_descent: Option<u16>,
    pub avg_heart_rate: Option<u8>,
    pub max_heart_rate: Option<u8>,
    pub avg_vert_speed: Option<f64>,
    pub total_calories: Option<u32>,
    pub total_moving_time: Option<f64>,
}
impl SplitSummaryMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            split_type: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            num_splits: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_timer_time: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_distance: match msg.data(5u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_speed: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_speed: match msg.data(7u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_ascent: match msg.data(8u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_descent: match msg.data(9u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_heart_rate: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            max_heart_rate: match msg.data(11u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_vert_speed: match msg.data(12u8) {
                Some(Data::Sint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_calories: match msg.data(13u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            total_moving_time: match msg.data(77u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ClimbProMessage {
    pub timestamp: Option<u32>,
    pub position_lat: Option<i32>,
    pub position_long: Option<i32>,
    pub climb_pro_event: Option<u8>,
    pub climb_number: Option<u16>,
    pub climb_category: Option<u8>,
    pub current_dist: Option<f32>,
}
impl ClimbProMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            position_lat: match msg.data(0u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            position_long: match msg.data(1u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            climb_pro_event: match msg.data(2u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            climb_number: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            climb_category: match msg.data(4u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            current_dist: match msg.data(5u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct FieldDescriptionMessage {
    pub developer_data_index: Option<u8>,
    pub field_definition_number: Option<u8>,
    pub fit_base_type_id: Option<u8>,
    pub field_name: Option<String>,
    pub array: Option<u8>,
    pub components: Option<String>,
    pub scale: Option<u8>,
    pub offset: Option<i8>,
    pub units: Option<String>,
    pub bits: Option<String>,
    pub accumulate: Option<String>,
    pub fit_base_unit_id: Option<u16>,
    pub native_mesg_num: Option<u16>,
    pub native_field_num: Option<u8>,
}
impl FieldDescriptionMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            developer_data_index: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            field_definition_number: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            fit_base_type_id: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            field_name: match msg.data(3u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            array: match msg.data(4u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            components: match msg.data(5u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            scale: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            offset: match msg.data(7u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            units: match msg.data(8u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            bits: match msg.data(9u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            accumulate: match msg.data(10u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            fit_base_unit_id: match msg.data(13u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            native_mesg_num: match msg.data(14u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            native_field_num: match msg.data(15u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct DeveloperDataIdMessage {
    pub developer_id: Option<Vec<u8>>,
    pub application_id: Option<Vec<u8>>,
    pub manufacturer_id: Option<u16>,
    pub developer_data_index: Option<u8>,
    pub application_version: Option<u32>,
}
impl DeveloperDataIdMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            developer_id: match msg.data(0u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
            application_id: match msg.data(1u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
            manufacturer_id: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            developer_data_index: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            application_version: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct CourseMessage {
    pub sport: Option<u8>,
    pub name: Option<String>,
    pub capabilities: Option<u32>,
    pub sub_sport: Option<u8>,
}
impl CourseMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            sport: match msg.data(4u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(5u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            capabilities: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            sub_sport: match msg.data(7u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct CoursePointMessage {
    pub message_index: Option<u16>,
    pub timestamp: Option<u32>,
    pub position_lat: Option<i32>,
    pub position_long: Option<i32>,
    pub distance: Option<f64>,
    pub type_: Option<u8>,
    pub name: Option<String>,
    pub favorite: Option<u8>,
}
impl CoursePointMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            timestamp: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            position_lat: match msg.data(2u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            position_long: match msg.data(3u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            distance: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            type_: match msg.data(5u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(6u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            favorite: match msg.data(8u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SegmentIdMessage {
    pub name: Option<String>,
    pub uuid: Option<String>,
    pub sport: Option<u8>,
    pub enabled: Option<u8>,
    pub user_profile_primary_key: Option<u32>,
    pub device_id: Option<u32>,
    pub default_race_leader: Option<u8>,
    pub delete_status: Option<u8>,
    pub selection_type: Option<u8>,
}
impl SegmentIdMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            name: match msg.data(0u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            uuid: match msg.data(1u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            sport: match msg.data(2u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            enabled: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            user_profile_primary_key: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            device_id: match msg.data(5u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            default_race_leader: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            delete_status: match msg.data(7u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            selection_type: match msg.data(8u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SegmentLeaderboardEntryMessage {
    pub message_index: Option<u16>,
    pub name: Option<String>,
    pub type_: Option<u8>,
    pub group_primary_key: Option<u32>,
    pub activity_id: Option<u32>,
    pub segment_time: Option<f64>,
    pub activity_id_string: Option<String>,
}
impl SegmentLeaderboardEntryMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(0u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            type_: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            group_primary_key: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            activity_id: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            segment_time: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            activity_id_string: match msg.data(5u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SegmentPointMessage {
    pub message_index: Option<u16>,
    pub position_lat: Option<i32>,
    pub position_long: Option<i32>,
    pub distance: Option<f64>,
    pub altitude: Option<f64>,
    pub leader_time: Option<Vec<u32>>,
    pub enhanced_altitude: Option<f64>,
}
impl SegmentPointMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            position_lat: match msg.data(1u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            position_long: match msg.data(2u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            distance: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            altitude: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            leader_time: match msg.data(5u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            enhanced_altitude: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SegmentLapMessage {
    pub message_index: Option<u16>,
    pub timestamp: Option<u32>,
    pub event: Option<u8>,
    pub event_type: Option<u8>,
    pub start_time: Option<u32>,
    pub start_position_lat: Option<i32>,
    pub start_position_long: Option<i32>,
    pub end_position_lat: Option<i32>,
    pub end_position_long: Option<i32>,
    pub total_elapsed_time: Option<f64>,
    pub total_timer_time: Option<f64>,
    pub total_distance: Option<f64>,
    pub total_cycles: Option<u32>,
    pub total_calories: Option<u16>,
    pub total_fat_calories: Option<u16>,
    pub avg_speed: Option<f64>,
    pub max_speed: Option<f64>,
    pub avg_heart_rate: Option<u8>,
    pub max_heart_rate: Option<u8>,
    pub avg_cadence: Option<u8>,
    pub max_cadence: Option<u8>,
    pub avg_power: Option<u16>,
    pub max_power: Option<u16>,
    pub total_ascent: Option<u16>,
    pub total_descent: Option<u16>,
    pub sport: Option<u8>,
    pub event_group: Option<u8>,
    pub nec_lat: Option<i32>,
    pub nec_long: Option<i32>,
    pub swc_lat: Option<i32>,
    pub swc_long: Option<i32>,
    pub name: Option<String>,
    pub normalized_power: Option<u16>,
    pub left_right_balance: Option<u16>,
    pub sub_sport: Option<u8>,
    pub total_work: Option<u32>,
    pub avg_altitude: Option<f64>,
    pub max_altitude: Option<f64>,
    pub gps_accuracy: Option<u8>,
    pub avg_grade: Option<f64>,
    pub avg_pos_grade: Option<f64>,
    pub avg_neg_grade: Option<f64>,
    pub max_pos_grade: Option<f64>,
    pub max_neg_grade: Option<f64>,
    pub avg_temperature: Option<i8>,
    pub max_temperature: Option<i8>,
    pub total_moving_time: Option<f64>,
    pub avg_pos_vertical_speed: Option<f64>,
    pub avg_neg_vertical_speed: Option<f64>,
    pub max_pos_vertical_speed: Option<f64>,
    pub max_neg_vertical_speed: Option<f64>,
    pub time_in_hr_zone: Option<Vec<u32>>,
    pub time_in_speed_zone: Option<Vec<u32>>,
    pub time_in_cadence_zone: Option<Vec<u32>>,
    pub time_in_power_zone: Option<Vec<u32>>,
    pub repetition_num: Option<u16>,
    pub min_altitude: Option<f64>,
    pub min_heart_rate: Option<u8>,
    pub active_time: Option<f64>,
    pub wkt_step_index: Option<u16>,
    pub sport_event: Option<u8>,
    pub avg_left_torque_effectiveness: Option<f64>,
    pub avg_right_torque_effectiveness: Option<f64>,
    pub avg_left_pedal_smoothness: Option<f64>,
    pub avg_right_pedal_smoothness: Option<f64>,
    pub avg_combined_pedal_smoothness: Option<f64>,
    pub status: Option<u8>,
    pub uuid: Option<String>,
    pub avg_fractional_cadence: Option<f64>,
    pub max_fractional_cadence: Option<f64>,
    pub total_fractional_cycles: Option<f64>,
    pub front_gear_shift_count: Option<u16>,
    pub rear_gear_shift_count: Option<u16>,
    pub time_standing: Option<f64>,
    pub stand_count: Option<u16>,
    pub avg_left_pco: Option<i8>,
    pub avg_right_pco: Option<i8>,
    pub avg_left_power_phase: Option<Vec<u8>>,
    pub avg_left_power_phase_peak: Option<Vec<u8>>,
    pub avg_right_power_phase: Option<Vec<u8>>,
    pub avg_right_power_phase_peak: Option<Vec<u8>>,
    pub avg_power_position: Option<Vec<u16>>,
    pub max_power_position: Option<Vec<u16>>,
    pub avg_cadence_position: Option<Vec<u8>>,
    pub max_cadence_position: Option<Vec<u8>>,
    pub manufacturer: Option<u16>,
    pub total_grit: Option<f32>,
    pub total_flow: Option<f32>,
    pub avg_grit: Option<f32>,
    pub avg_flow: Option<f32>,
    pub total_fractional_ascent: Option<f64>,
    pub total_fractional_descent: Option<f64>,
    pub enhanced_avg_altitude: Option<f64>,
    pub enhanced_max_altitude: Option<f64>,
    pub enhanced_min_altitude: Option<f64>,
}
impl SegmentLapMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            event: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            event_type: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            start_time: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            start_position_lat: match msg.data(3u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            start_position_long: match msg.data(4u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            end_position_lat: match msg.data(5u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            end_position_long: match msg.data(6u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            total_elapsed_time: match msg.data(7u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_timer_time: match msg.data(8u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            total_distance: match msg.data(9u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            total_cycles: match msg.data(10u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            total_calories: match msg.data(11u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_fat_calories: match msg.data(12u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_speed: match msg.data(13u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_speed: match msg.data(14u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_heart_rate: match msg.data(15u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            max_heart_rate: match msg.data(16u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_cadence: match msg.data(17u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            max_cadence: match msg.data(18u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_power: match msg.data(19u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            max_power: match msg.data(20u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_ascent: match msg.data(21u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_descent: match msg.data(22u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sport: match msg.data(23u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            event_group: match msg.data(24u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            nec_lat: match msg.data(25u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            nec_long: match msg.data(26u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            swc_lat: match msg.data(27u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            swc_long: match msg.data(28u8) {
                Some(Data::Sint32(v)) => Some(*v),
                _ => None,
            },
            name: match msg.data(29u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            normalized_power: match msg.data(30u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            left_right_balance: match msg.data(31u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sub_sport: match msg.data(32u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            total_work: match msg.data(33u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            avg_altitude: match msg.data(34u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            max_altitude: match msg.data(35u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            gps_accuracy: match msg.data(36u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            avg_grade: match msg.data(37u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_pos_grade: match msg.data(38u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_neg_grade: match msg.data(39u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            max_pos_grade: match msg.data(40u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            max_neg_grade: match msg.data(41u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_temperature: match msg.data(42u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            max_temperature: match msg.data(43u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            total_moving_time: match msg.data(44u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_pos_vertical_speed: match msg.data(45u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_neg_vertical_speed: match msg.data(46u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_pos_vertical_speed: match msg.data(47u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_neg_vertical_speed: match msg.data(48u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            time_in_hr_zone: match msg.data(49u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_speed_zone: match msg.data(50u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_cadence_zone: match msg.data(51u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            time_in_power_zone: match msg.data(52u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            repetition_num: match msg.data(53u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            min_altitude: match msg.data(54u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            min_heart_rate: match msg.data(55u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            active_time: match msg.data(56u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            wkt_step_index: match msg.data(57u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sport_event: match msg.data(58u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            avg_left_torque_effectiveness: match msg.data(59u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_right_torque_effectiveness: match msg.data(60u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_left_pedal_smoothness: match msg.data(61u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_right_pedal_smoothness: match msg.data(62u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            avg_combined_pedal_smoothness: match msg.data(63u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            status: match msg.data(64u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            uuid: match msg.data(65u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            avg_fractional_cadence: match msg.data(66u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            max_fractional_cadence: match msg.data(67u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            total_fractional_cycles: match msg.data(68u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            front_gear_shift_count: match msg.data(69u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            rear_gear_shift_count: match msg.data(70u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            time_standing: match msg.data(71u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            stand_count: match msg.data(72u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_left_pco: match msg.data(73u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            avg_right_pco: match msg.data(74u8) {
                Some(Data::Sint8(v)) => Some(*v),
                _ => None,
            },
            avg_left_power_phase: match msg.data(75u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_left_power_phase_peak: match msg.data(76u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_right_power_phase: match msg.data(77u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_right_power_phase_peak: match msg.data(78u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_power_position: match msg.data(79u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_power_position: match msg.data(80u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            avg_cadence_position: match msg.data(81u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            max_cadence_position: match msg.data(82u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            manufacturer: match msg.data(83u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            total_grit: match msg.data(84u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            total_flow: match msg.data(85u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            avg_grit: match msg.data(86u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            avg_flow: match msg.data(87u8) {
                Some(Data::Float32(v)) => Some(*v),
                _ => None,
            },
            total_fractional_ascent: match msg.data(89u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            total_fractional_descent: match msg.data(90u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            enhanced_avg_altitude: match msg.data(91u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            enhanced_max_altitude: match msg.data(92u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
            enhanced_min_altitude: match msg.data(93u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 5f64 - 500f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SegmentFileMessage {
    pub message_index: Option<u16>,
    pub file_uuid: Option<String>,
    pub enabled: Option<u8>,
    pub user_profile_primary_key: Option<u32>,
    pub leader_type: Option<Vec<u8>>,
    pub leader_group_primary_key: Option<Vec<u32>>,
    pub leader_activity_id: Option<Vec<u32>>,
    pub leader_activity_id_string: Option<String>,
    pub default_race_leader: Option<u8>,
}
impl SegmentFileMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            file_uuid: match msg.data(1u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            enabled: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            user_profile_primary_key: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            leader_type: match msg.data(7u8) {
                Some(Data::EnumArray(v)) => Some(v.clone()),
                _ => None,
            },
            leader_group_primary_key: match msg.data(8u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            leader_activity_id: match msg.data(9u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            leader_activity_id_string: match msg.data(10u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            default_race_leader: match msg.data(11u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct WorkoutMessage {
    pub message_index: Option<u16>,
    pub sport: Option<u8>,
    pub capabilities: Option<u32>,
    pub num_valid_steps: Option<u16>,
    pub wkt_name: Option<String>,
    pub sub_sport: Option<u8>,
    pub pool_length: Option<f64>,
    pub pool_length_unit: Option<u8>,
}
impl WorkoutMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sport: match msg.data(4u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            capabilities: match msg.data(5u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            num_valid_steps: match msg.data(6u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            wkt_name: match msg.data(8u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            sub_sport: match msg.data(11u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            pool_length: match msg.data(14u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            pool_length_unit: match msg.data(15u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct WorkoutSessionMessage {
    pub message_index: Option<u16>,
    pub sport: Option<u8>,
    pub sub_sport: Option<u8>,
    pub num_valid_steps: Option<u16>,
    pub first_step_index: Option<u16>,
    pub pool_length: Option<f64>,
    pub pool_length_unit: Option<u8>,
}
impl WorkoutSessionMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            sport: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            sub_sport: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            num_valid_steps: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            first_step_index: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            pool_length: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            pool_length_unit: match msg.data(5u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct WorkoutStepMessage {
    pub message_index: Option<u16>,
    pub wkt_step_name: Option<String>,
    pub duration_type: Option<u8>,
    pub duration_value: Option<u32>,
    pub target_type: Option<u8>,
    pub target_value: Option<u32>,
    pub custom_target_value_low: Option<u32>,
    pub custom_target_value_high: Option<u32>,
    pub intensity: Option<u8>,
    pub notes: Option<String>,
    pub equipment: Option<u8>,
    pub exercise_category: Option<u16>,
    pub exercise_name: Option<u16>,
    pub exercise_weight: Option<f64>,
    pub weight_display_unit: Option<u16>,
    pub secondary_target_type: Option<u8>,
    pub secondary_target_value: Option<u32>,
    pub secondary_custom_target_value_low: Option<u32>,
    pub secondary_custom_target_value_high: Option<u32>,
}
impl WorkoutStepMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            wkt_step_name: match msg.data(0u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            duration_type: match msg.data(1u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            duration_value: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            target_type: match msg.data(3u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            target_value: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            custom_target_value_low: match msg.data(5u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            custom_target_value_high: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            intensity: match msg.data(7u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            notes: match msg.data(8u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
            equipment: match msg.data(9u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            exercise_category: match msg.data(10u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            exercise_name: match msg.data(11u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            exercise_weight: match msg.data(12u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            weight_display_unit: match msg.data(13u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            secondary_target_type: match msg.data(19u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            secondary_target_value: match msg.data(20u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            secondary_custom_target_value_low: match msg.data(21u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            secondary_custom_target_value_high: match msg.data(22u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ExerciseTitleMessage {
    pub message_index: Option<u16>,
    pub exercise_category: Option<u16>,
    pub exercise_name: Option<u16>,
    pub wkt_step_name: Option<String>,
}
impl ExerciseTitleMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            exercise_category: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            exercise_name: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            wkt_step_name: match msg.data(2u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ScheduleMessage {
    pub manufacturer: Option<u16>,
    pub product: Option<u16>,
    pub serial_number: Option<u32>,
    pub time_created: Option<u32>,
    pub completed: Option<u8>,
    pub type_: Option<u8>,
    pub scheduled_time: Option<u32>,
}
impl ScheduleMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            manufacturer: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            product: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            serial_number: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            time_created: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            completed: match msg.data(4u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            type_: match msg.data(5u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            scheduled_time: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct TotalsMessage {
    pub message_index: Option<u16>,
    pub timestamp: Option<u32>,
    pub timer_time: Option<u32>,
    pub distance: Option<u32>,
    pub calories: Option<u32>,
    pub sport: Option<u8>,
    pub elapsed_time: Option<u32>,
    pub sessions: Option<u16>,
    pub active_time: Option<u32>,
    pub sport_index: Option<u8>,
}
impl TotalsMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            message_index: match msg.data(254u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timer_time: match msg.data(0u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            distance: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            calories: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            sport: match msg.data(3u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            elapsed_time: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            sessions: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            active_time: match msg.data(6u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            sport_index: match msg.data(9u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct WeightScaleMessage {
    pub timestamp: Option<u32>,
    pub weight: Option<f64>,
    pub percent_fat: Option<f64>,
    pub percent_hydration: Option<f64>,
    pub visceral_fat_mass: Option<f64>,
    pub bone_mass: Option<f64>,
    pub muscle_mass: Option<f64>,
    pub basal_met: Option<f64>,
    pub physique_rating: Option<u8>,
    pub active_met: Option<f64>,
    pub metabolic_age: Option<u8>,
    pub visceral_fat_rating: Option<u8>,
    pub user_profile_index: Option<u16>,
    pub bmi: Option<f64>,
}
impl WeightScaleMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            weight: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            percent_fat: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            percent_hydration: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            visceral_fat_mass: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            bone_mass: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            muscle_mass: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            basal_met: match msg.data(7u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 4f64 - 0f64),
                _ => None,
            },
            physique_rating: match msg.data(8u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            active_met: match msg.data(9u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 4f64 - 0f64),
                _ => None,
            },
            metabolic_age: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            visceral_fat_rating: match msg.data(11u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            user_profile_index: match msg.data(12u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            bmi: match msg.data(13u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct BloodPressureMessage {
    pub timestamp: Option<u32>,
    pub systolic_pressure: Option<u16>,
    pub diastolic_pressure: Option<u16>,
    pub mean_arterial_pressure: Option<u16>,
    pub map_3_sample_mean: Option<u16>,
    pub map_morning_values: Option<u16>,
    pub map_evening_values: Option<u16>,
    pub heart_rate: Option<u8>,
    pub heart_rate_type: Option<u8>,
    pub status: Option<u8>,
    pub user_profile_index: Option<u16>,
}
impl BloodPressureMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            systolic_pressure: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            diastolic_pressure: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            mean_arterial_pressure: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            map_3_sample_mean: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            map_morning_values: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            map_evening_values: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            heart_rate: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            heart_rate_type: match msg.data(7u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            status: match msg.data(8u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            user_profile_index: match msg.data(9u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct MonitoringInfoMessage {
    pub timestamp: Option<u32>,
    pub local_timestamp: Option<u32>,
    pub activity_type: Option<Vec<u8>>,
    pub cycles_to_distance: Option<Vec<u16>>,
    pub cycles_to_calories: Option<Vec<u16>>,
    pub resting_metabolic_rate: Option<u16>,
}
impl MonitoringInfoMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            local_timestamp: match msg.data(0u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            activity_type: match msg.data(1u8) {
                Some(Data::EnumArray(v)) => Some(v.clone()),
                _ => None,
            },
            cycles_to_distance: match msg.data(3u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            cycles_to_calories: match msg.data(4u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            resting_metabolic_rate: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct MonitoringMessage {
    pub timestamp: Option<u32>,
    pub device_index: Option<u8>,
    pub calories: Option<u16>,
    pub distance: Option<f64>,
    pub cycles: Option<f64>,
    pub active_time: Option<f64>,
    pub activity_type: Option<u8>,
    pub activity_subtype: Option<u8>,
    pub activity_level: Option<u8>,
    pub distance_16: Option<u16>,
    pub cycles_16: Option<u16>,
    pub active_time_16: Option<u16>,
    pub local_timestamp: Option<u32>,
    pub temperature: Option<f64>,
    pub temperature_min: Option<f64>,
    pub temperature_max: Option<f64>,
    pub activity_time: Option<Vec<u16>>,
    pub active_calories: Option<u16>,
    pub current_activity_type_intensity: Option<u8>,
    pub timestamp_min_8: Option<u8>,
    pub timestamp_16: Option<u16>,
    pub heart_rate: Option<u8>,
    pub intensity: Option<f64>,
    pub duration_min: Option<u16>,
    pub duration: Option<u32>,
    pub ascent: Option<f64>,
    pub descent: Option<f64>,
    pub moderate_activity_minutes: Option<u16>,
    pub vigorous_activity_minutes: Option<u16>,
}
impl MonitoringMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            device_index: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            calories: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            distance: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            cycles: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 2f64 - 0f64),
                _ => None,
            },
            active_time: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            activity_type: match msg.data(5u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            activity_subtype: match msg.data(6u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            activity_level: match msg.data(7u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            distance_16: match msg.data(8u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            cycles_16: match msg.data(9u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            active_time_16: match msg.data(10u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            local_timestamp: match msg.data(11u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            temperature: match msg.data(12u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            temperature_min: match msg.data(14u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            temperature_max: match msg.data(15u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            activity_time: match msg.data(16u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
            active_calories: match msg.data(19u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            current_activity_type_intensity: match msg.data(24u8) {
                Some(Data::Byte(v)) => Some(*v),
                _ => None,
            },
            timestamp_min_8: match msg.data(25u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            timestamp_16: match msg.data(26u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            heart_rate: match msg.data(27u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            intensity: match msg.data(28u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            duration_min: match msg.data(29u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            duration: match msg.data(30u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            ascent: match msg.data(31u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            descent: match msg.data(32u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            moderate_activity_minutes: match msg.data(33u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            vigorous_activity_minutes: match msg.data(34u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct MonitoringHrDataMessage {
    pub timestamp: Option<u32>,
    pub resting_heart_rate: Option<u8>,
    pub current_day_resting_heart_rate: Option<u8>,
}
impl MonitoringHrDataMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            resting_heart_rate: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            current_day_resting_heart_rate: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct Spo2DataMessage {
    pub timestamp: Option<u32>,
    pub reading_spo2: Option<u8>,
    pub reading_confidence: Option<u8>,
    pub mode: Option<u8>,
}
impl Spo2DataMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            reading_spo2: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            reading_confidence: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            mode: match msg.data(2u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct HrMessage {
    pub timestamp: Option<u32>,
    pub fractional_timestamp: Option<f64>,
    pub time256: Option<f64>,
    pub filtered_bpm: Option<Vec<u8>>,
    pub event_timestamp: Option<Vec<u32>>,
    pub event_timestamp_12: Option<Vec<u8>>,
}
impl HrMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            fractional_timestamp: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 32768f64 - 0f64),
                _ => None,
            },
            time256: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v as f64 / 256f64 - 0f64),
                _ => None,
            },
            filtered_bpm: match msg.data(6u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
            event_timestamp: match msg.data(9u8) {
                Some(Data::Uint32Array(v)) => Some(v.clone()),
                _ => None,
            },
            event_timestamp_12: match msg.data(10u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct StressLevelMessage {
    pub stress_level_value: Option<i16>,
    pub stress_level_time: Option<u32>,
}
impl StressLevelMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            stress_level_value: match msg.data(0u8) {
                Some(Data::Sint16(v)) => Some(*v),
                _ => None,
            },
            stress_level_time: match msg.data(1u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct MaxMetDataMessage {
    pub update_time: Option<u32>,
    pub vo2_max: Option<f64>,
    pub sport: Option<u8>,
    pub sub_sport: Option<u8>,
    pub max_met_category: Option<u8>,
    pub calibrated_data: Option<u8>,
    pub hr_source: Option<u8>,
    pub speed_source: Option<u8>,
}
impl MaxMetDataMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            update_time: match msg.data(0u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            vo2_max: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 10f64 - 0f64),
                _ => None,
            },
            sport: match msg.data(5u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            sub_sport: match msg.data(6u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            max_met_category: match msg.data(8u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            calibrated_data: match msg.data(9u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            hr_source: match msg.data(12u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            speed_source: match msg.data(13u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct MemoGlobMessage {
    pub part_index: Option<u32>,
    pub memo: Option<Vec<u8>>,
    pub mesg_num: Option<u16>,
    pub parent_index: Option<u16>,
    pub field_num: Option<u8>,
    pub data: Option<Vec<u8>>,
}
impl MemoGlobMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            part_index: match msg.data(250u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            memo: match msg.data(0u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
            mesg_num: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            parent_index: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            field_num: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            data: match msg.data(4u8) {
                Some(Data::Uint8Array(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SleepLevelMessage {
    pub timestamp: Option<u32>,
    pub sleep_level: Option<u8>,
}
impl SleepLevelMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            sleep_level: match msg.data(0u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct AntChannelIdMessage {
    pub channel_number: Option<u8>,
    pub device_type: Option<u8>,
    pub device_number: Option<u16>,
    pub transmission_type: Option<u8>,
    pub device_index: Option<u8>,
}
impl AntChannelIdMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            channel_number: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            device_type: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            device_number: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            transmission_type: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            device_index: match msg.data(4u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct AntRxMessage {
    pub timestamp: Option<u32>,
    pub fractional_timestamp: Option<f64>,
    pub mesg_id: Option<u8>,
    pub mesg_data: Option<Vec<u8>>,
    pub channel_number: Option<u8>,
    pub data: Option<Vec<u8>>,
}
impl AntRxMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            fractional_timestamp: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 32768f64 - 0f64),
                _ => None,
            },
            mesg_id: match msg.data(1u8) {
                Some(Data::Byte(v)) => Some(*v),
                _ => None,
            },
            mesg_data: match msg.data(2u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
            channel_number: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            data: match msg.data(4u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct AntTxMessage {
    pub timestamp: Option<u32>,
    pub fractional_timestamp: Option<f64>,
    pub mesg_id: Option<u8>,
    pub mesg_data: Option<Vec<u8>>,
    pub channel_number: Option<u8>,
    pub data: Option<Vec<u8>>,
}
impl AntTxMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            fractional_timestamp: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 32768f64 - 0f64),
                _ => None,
            },
            mesg_id: match msg.data(1u8) {
                Some(Data::Byte(v)) => Some(*v),
                _ => None,
            },
            mesg_data: match msg.data(2u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
            channel_number: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            data: match msg.data(4u8) {
                Some(Data::ByteArray(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ExdScreenConfigurationMessage {
    pub screen_index: Option<u8>,
    pub field_count: Option<u8>,
    pub layout: Option<u8>,
    pub screen_enabled: Option<u8>,
}
impl ExdScreenConfigurationMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            screen_index: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            field_count: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            layout: match msg.data(2u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            screen_enabled: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ExdDataFieldConfigurationMessage {
    pub screen_index: Option<u8>,
    pub concept_field: Option<u8>,
    pub field_id: Option<u8>,
    pub concept_count: Option<u8>,
    pub display_type: Option<u8>,
    pub title: Option<String>,
}
impl ExdDataFieldConfigurationMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            screen_index: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            concept_field: match msg.data(1u8) {
                Some(Data::Byte(v)) => Some(*v),
                _ => None,
            },
            field_id: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            concept_count: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            display_type: match msg.data(4u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            title: match msg.data(5u8) {
                Some(Data::String(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct ExdDataConceptConfigurationMessage {
    pub screen_index: Option<u8>,
    pub concept_field: Option<u8>,
    pub field_id: Option<u8>,
    pub concept_index: Option<u8>,
    pub data_page: Option<u8>,
    pub concept_key: Option<u8>,
    pub scaling: Option<u8>,
    pub data_units: Option<u8>,
    pub qualifier: Option<u8>,
    pub descriptor: Option<u8>,
    pub is_signed: Option<u8>,
}
impl ExdDataConceptConfigurationMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            screen_index: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            concept_field: match msg.data(1u8) {
                Some(Data::Byte(v)) => Some(*v),
                _ => None,
            },
            field_id: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            concept_index: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            data_page: match msg.data(4u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            concept_key: match msg.data(5u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            scaling: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            data_units: match msg.data(8u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            qualifier: match msg.data(9u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            descriptor: match msg.data(10u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
            is_signed: match msg.data(11u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct DiveSummaryMessage {
    pub timestamp: Option<u32>,
    pub reference_mesg: Option<u16>,
    pub reference_index: Option<u16>,
    pub avg_depth: Option<f64>,
    pub max_depth: Option<f64>,
    pub surface_interval: Option<u32>,
    pub start_cns: Option<u8>,
    pub end_cns: Option<u8>,
    pub start_n2: Option<u16>,
    pub end_n2: Option<u16>,
    pub o2_toxicity: Option<u16>,
    pub dive_number: Option<u32>,
    pub bottom_time: Option<f64>,
    pub avg_pressure_sac: Option<f64>,
    pub avg_volume_sac: Option<f64>,
    pub avg_rmv: Option<f64>,
    pub descent_time: Option<f64>,
    pub ascent_time: Option<f64>,
    pub avg_ascent_rate: Option<f64>,
    pub avg_descent_rate: Option<f64>,
    pub max_ascent_rate: Option<f64>,
    pub max_descent_rate: Option<f64>,
    pub hang_time: Option<f64>,
}
impl DiveSummaryMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            reference_mesg: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            reference_index: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            avg_depth: match msg.data(2u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_depth: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            surface_interval: match msg.data(4u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            start_cns: match msg.data(5u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            end_cns: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            start_n2: match msg.data(7u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            end_n2: match msg.data(8u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            o2_toxicity: match msg.data(9u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            dive_number: match msg.data(10u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            bottom_time: match msg.data(11u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_pressure_sac: match msg.data(12u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_volume_sac: match msg.data(13u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            avg_rmv: match msg.data(14u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            descent_time: match msg.data(15u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            ascent_time: match msg.data(16u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_ascent_rate: match msg.data(17u8) {
                Some(Data::Sint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            avg_descent_rate: match msg.data(22u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_ascent_rate: match msg.data(23u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            max_descent_rate: match msg.data(24u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
            hang_time: match msg.data(25u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 1000f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct HrvMessage {
    pub time: Option<Vec<u16>>,
}
impl HrvMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            time: match msg.data(0u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct BeatIntervalsMessage {
    pub timestamp: Option<u32>,
    pub timestamp_ms: Option<u16>,
    pub time: Option<Vec<u16>>,
}
impl BeatIntervalsMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            timestamp_ms: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v),
                _ => None,
            },
            time: match msg.data(1u8) {
                Some(Data::Uint16Array(v)) => Some(v.clone()),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct HrvStatusSummaryMessage {
    pub timestamp: Option<u32>,
    pub weekly_average: Option<f64>,
    pub last_night_average: Option<f64>,
    pub last_night_5_min_high: Option<f64>,
    pub baseline_low_upper: Option<f64>,
    pub baseline_balanced_lower: Option<f64>,
    pub baseline_balanced_upper: Option<f64>,
    pub status: Option<u8>,
}
impl HrvStatusSummaryMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            weekly_average: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            last_night_average: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            last_night_5_min_high: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            baseline_low_upper: match msg.data(3u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            baseline_balanced_lower: match msg.data(4u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            baseline_balanced_upper: match msg.data(5u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
            status: match msg.data(6u8) {
                Some(Data::Enum(v)) => Some(*v),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct HrvValueMessage {
    pub timestamp: Option<u32>,
    pub value: Option<f64>,
}
impl HrvValueMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            value: match msg.data(0u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 128f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct RespirationRateMessage {
    pub timestamp: Option<u32>,
    pub respiration_rate: Option<f64>,
}
impl RespirationRateMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            respiration_rate: match msg.data(0u8) {
                Some(Data::Sint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct TankUpdateMessage {
    pub timestamp: Option<u32>,
    pub sensor: Option<u32>,
    pub pressure: Option<f64>,
}
impl TankUpdateMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            sensor: match msg.data(0u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            pressure: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct TankSummaryMessage {
    pub timestamp: Option<u32>,
    pub sensor: Option<u32>,
    pub start_pressure: Option<f64>,
    pub end_pressure: Option<f64>,
    pub volume_used: Option<f64>,
}
impl TankSummaryMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            timestamp: match msg.data(253u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            sensor: match msg.data(0u8) {
                Some(Data::Uint32(v)) => Some(*v),
                _ => None,
            },
            start_pressure: match msg.data(1u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            end_pressure: match msg.data(2u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
            volume_used: match msg.data(3u8) {
                Some(Data::Uint32(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
        }
    }
}
#[derive(Debug)]
pub struct SleepAssessmentMessage {
    pub combined_awake_score: Option<u8>,
    pub awake_time_score: Option<u8>,
    pub awakenings_count_score: Option<u8>,
    pub deep_sleep_score: Option<u8>,
    pub sleep_duration_score: Option<u8>,
    pub light_sleep_score: Option<u8>,
    pub overall_sleep_score: Option<u8>,
    pub sleep_quality_score: Option<u8>,
    pub sleep_recovery_score: Option<u8>,
    pub rem_sleep_score: Option<u8>,
    pub sleep_restlessness_score: Option<u8>,
    pub awakenings_count: Option<u8>,
    pub interruptions_score: Option<u8>,
    pub average_stress_during_sleep: Option<f64>,
}
impl SleepAssessmentMessage {
    pub fn from_data_message(msg: &DataMessage) -> Self {
        Self {
            combined_awake_score: match msg.data(0u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            awake_time_score: match msg.data(1u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            awakenings_count_score: match msg.data(2u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            deep_sleep_score: match msg.data(3u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            sleep_duration_score: match msg.data(4u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            light_sleep_score: match msg.data(5u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            overall_sleep_score: match msg.data(6u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            sleep_quality_score: match msg.data(7u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            sleep_recovery_score: match msg.data(8u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            rem_sleep_score: match msg.data(9u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            sleep_restlessness_score: match msg.data(10u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            awakenings_count: match msg.data(11u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            interruptions_score: match msg.data(14u8) {
                Some(Data::Uint8(v)) => Some(*v),
                _ => None,
            },
            average_stress_during_sleep: match msg.data(15u8) {
                Some(Data::Uint16(v)) => Some(*v as f64 / 100f64 - 0f64),
                _ => None,
            },
        }
    }
}
