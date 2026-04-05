use std::{fs::File, io::Read, path::Path};

use serde::{Deserialize, Serialize};

use crate::{
    error::Result,
    profile::{
        messages::{DeviceInfoMessage, EventMessage, FileIdMessage, LapMessage, RecordMessage, SessionMessage},
        types::{MesgNum, Sport, SubSport},
    },
    protocol::DataMessage,
    reader::Reader,
};

const SEMICIRCLES_TO_DEGREES: f64 = 180.0 / (1u32 << 31) as f64;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Activity {
    pub file_id: Option<FileId>,
    pub sessions: Vec<Session>,
    pub laps: Vec<Lap>,
    pub records: Vec<Record>,
    pub events: Vec<Event>,
    pub device_infos: Vec<DeviceInfo>,
}

impl Activity {
    pub fn from_reader<R: Read>(r: R) -> Result<Self> {
        let mut reader = Reader::from_reader(r);
        let mut activity = Activity::default();

        for mesg in reader.data_messages() {
            let mesg = mesg?;
            match mesg.mesg_num() {
                MesgNum::FileId => activity.file_id = Some(FileId::from(&mesg)),
                MesgNum::Session => activity.sessions.push(Session::from(&mesg)),
                MesgNum::Lap => activity.laps.push(Lap::from(&mesg)),
                MesgNum::Record => activity.records.push(Record::from(&mesg)),
                MesgNum::Event => activity.events.push(Event::from(&mesg)),
                MesgNum::DeviceInfo => activity.device_infos.push(DeviceInfo::from(&mesg)),
                _ => {}
            }
        }

        Ok(activity)
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_reader(File::open(path)?)
    }

    /// Sport of the first session, if present.
    pub fn sport(&self) -> Option<Sport> {
        self.sessions.first().and_then(|s| s.sport_enum())
    }

    /// Total elapsed time in seconds across all sessions.
    pub fn total_elapsed_time(&self) -> Option<f32> {
        let mut any = false;
        let sum = self.sessions.iter().filter_map(|s| s.total_elapsed_time).inspect(|_| any = true).sum();
        if any { Some(sum) } else { None }
    }

    /// Total distance in metres across all sessions.
    pub fn total_distance(&self) -> Option<f32> {
        let mut any = false;
        let sum = self.sessions.iter().filter_map(|s| s.total_distance).inspect(|_| any = true).sum();
        if any { Some(sum) } else { None }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileId {
    pub type_: Option<u8>,
    pub manufacturer: Option<u16>,
    pub product: Option<u16>,
    pub serial_number: Option<u32>,
    pub time_created: Option<u32>,
}

impl From<&DataMessage> for FileId {
    fn from(msg: &DataMessage) -> Self {
        let m = FileIdMessage::from_data_message(msg);
        Self {
            type_: m.type_,
            manufacturer: m.manufacturer,
            product: m.product,
            serial_number: m.serial_number,
            time_created: m.time_created,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub start_time: Option<u32>,
    pub sport: Option<u8>,
    pub sub_sport: Option<u8>,
    pub total_elapsed_time: Option<f32>,
    pub total_timer_time: Option<f32>,
    pub total_distance: Option<f32>,
    pub total_calories: Option<u16>,
    pub avg_heart_rate: Option<u8>,
    pub max_heart_rate: Option<u8>,
    pub avg_speed: Option<f32>,
    pub max_speed: Option<f32>,
    pub avg_cadence: Option<u8>,
    pub avg_power: Option<u16>,
    pub total_ascent: Option<u16>,
    pub total_descent: Option<u16>,
}

impl Session {
    pub fn sport_enum(&self) -> Option<Sport> {
        self.sport.map(Sport::from)
    }

    pub fn sub_sport_enum(&self) -> Option<SubSport> {
        self.sub_sport.map(SubSport::from)
    }
}

impl From<&DataMessage> for Session {
    fn from(msg: &DataMessage) -> Self {
        let m = SessionMessage::from_data_message(msg);
        Self {
            start_time: m.start_time,
            sport: m.sport,
            sub_sport: m.sub_sport,
            total_elapsed_time: m.total_elapsed_time.map(|v| v as f32),
            total_timer_time: m.total_timer_time.map(|v| v as f32),
            total_distance: m.total_distance.map(|v| v as f32),
            total_calories: m.total_calories,
            avg_heart_rate: m.avg_heart_rate,
            max_heart_rate: m.max_heart_rate,
            avg_speed: m.avg_speed.map(|v| v as f32),
            max_speed: m.max_speed.map(|v| v as f32),
            avg_cadence: m.avg_cadence,
            avg_power: m.avg_power,
            total_ascent: m.total_ascent,
            total_descent: m.total_descent,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lap {
    pub start_time: Option<u32>,
    pub total_elapsed_time: Option<f32>,
    pub total_distance: Option<f32>,
    pub total_calories: Option<u16>,
    pub avg_heart_rate: Option<u8>,
    pub max_heart_rate: Option<u8>,
    pub avg_speed: Option<f32>,
    pub max_speed: Option<f32>,
    pub avg_cadence: Option<u8>,
    pub avg_power: Option<u16>,
    pub total_ascent: Option<u16>,
    pub total_descent: Option<u16>,
}

impl From<&DataMessage> for Lap {
    fn from(msg: &DataMessage) -> Self {
        let m = LapMessage::from_data_message(msg);
        Self {
            start_time: m.start_time,
            total_elapsed_time: m.total_elapsed_time.map(|v| v as f32),
            total_distance: m.total_distance.map(|v| v as f32),
            total_calories: m.total_calories,
            avg_heart_rate: m.avg_heart_rate,
            max_heart_rate: m.max_heart_rate,
            avg_speed: m.avg_speed.map(|v| v as f32),
            max_speed: m.max_speed.map(|v| v as f32),
            avg_cadence: m.avg_cadence,
            avg_power: m.avg_power,
            total_ascent: m.total_ascent,
            total_descent: m.total_descent,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub timestamp: Option<u32>,
    pub position_lat: Option<f64>,
    pub position_long: Option<f64>,
    pub altitude: Option<f32>,
    pub heart_rate: Option<u8>,
    pub cadence: Option<u8>,
    pub distance: Option<f32>,
    pub speed: Option<f32>,
    pub power: Option<u16>,
    pub temperature: Option<i8>,
    pub grade: Option<f32>,
}

impl From<&DataMessage> for Record {
    fn from(msg: &DataMessage) -> Self {
        let m = RecordMessage::from_data_message(msg);
        Self {
            timestamp: m.timestamp,
            position_lat: m.position_lat.map(|v| v as f64 * SEMICIRCLES_TO_DEGREES),
            position_long: m.position_long.map(|v| v as f64 * SEMICIRCLES_TO_DEGREES),
            altitude: m.enhanced_altitude.map(|v| v as f32).or_else(|| m.altitude.map(|v| v as f32)),
            heart_rate: m.heart_rate,
            cadence: m.cadence,
            distance: m.distance.map(|v| v as f32),
            speed: m.enhanced_speed.map(|v| v as f32).or_else(|| m.speed.map(|v| v as f32)),
            power: m.power,
            temperature: m.temperature,
            grade: m.grade.map(|v| v as f32),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub timestamp: Option<u32>,
    pub event: Option<u8>,
    pub event_type: Option<u8>,
    pub data: Option<u32>,
}

impl From<&DataMessage> for Event {
    fn from(msg: &DataMessage) -> Self {
        let m = EventMessage::from_data_message(msg);
        Self {
            timestamp: m.timestamp,
            event: m.event,
            event_type: m.event_type,
            data: m.data,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub timestamp: Option<u32>,
    pub manufacturer: Option<u16>,
    pub product: Option<u16>,
    pub serial_number: Option<u32>,
    pub software_version: Option<f32>,
}

impl From<&DataMessage> for DeviceInfo {
    fn from(msg: &DataMessage) -> Self {
        let m = DeviceInfoMessage::from_data_message(msg);
        Self {
            timestamp: m.timestamp,
            manufacturer: m.manufacturer,
            product: m.product,
            serial_number: m.serial_number,
            software_version: m.software_version.map(|v| v as f32),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn fit_crc(data: &[u8]) -> u16 {
        const CRC_TABLE: [u16; 16] = [
            0x0000, 0xCC01, 0xD801, 0x1400, 0xF001, 0x3C00, 0x2800, 0xE401,
            0xA001, 0x6C00, 0x7800, 0xB401, 0x5000, 0x9C01, 0x8801, 0x4400,
        ];
        let mut crc: u16 = 0;
        for &byte in data {
            let tmp = CRC_TABLE[(crc & 0xF) as usize];
            let mut c = (crc >> 4) & 0x0FFF;
            c ^= tmp ^ CRC_TABLE[(byte & 0xF) as usize];
            let tmp = CRC_TABLE[(c & 0xF) as usize];
            c = (c >> 4) & 0x0FFF;
            c ^= tmp ^ CRC_TABLE[((byte >> 4) & 0xF) as usize];
            crc = c;
        }
        crc
    }

    /// Wraps payload bytes in a valid FIT file: 14-byte header + payload + 2-byte CRC.
    fn build_fit(payload: Vec<u8>) -> Vec<u8> {
        let data_size = payload.len() as u32;
        let mut bytes = vec![
            0x0E, 0x10, 0x00, 0x00,
            (data_size & 0xFF) as u8,
            ((data_size >> 8) & 0xFF) as u8,
            ((data_size >> 16) & 0xFF) as u8,
            ((data_size >> 24) & 0xFF) as u8,
            0x2E, 0x46, 0x49, 0x54, // ".FIT"
            0x00, 0x00,              // header CRC (not validated by reader)
        ];
        bytes.extend_from_slice(&payload);
        let crc = fit_crc(&bytes);
        bytes.extend_from_slice(&crc.to_le_bytes());
        bytes
    }

    #[test]
    fn test_session_fields_parsed() {
        // Session (global=18): sport=2, total_elapsed_time=3600s, total_distance=40000m.
        // total_elapsed_time stored as Uint32 in ms (/1000): 3_600_000 = 0x36EE80 → LE 80 EE 36 00
        // total_distance stored as Uint32 in cm (/100):      4_000_000 = 0x3D0900 → LE 00 09 3D 00
        #[rustfmt::skip]
        let payload = vec![
            // Definition: local=0, LE, global=18, 3 fields
            0x40, 0x00, 0x00, 0x12, 0x00, 0x03,
            0x05, 0x01, 0x00,           // field 5 (sport): Enum
            0x07, 0x04, 0x86,           // field 7 (total_elapsed_time): Uint32
            0x09, 0x04, 0x86,           // field 9 (total_distance): Uint32
            // Data record
            0x00,
            0x02,                       // sport = 2
            0x80, 0xEE, 0x36, 0x00,     // total_elapsed_time = 3_600_000
            0x00, 0x09, 0x3D, 0x00,     // total_distance = 4_000_000
        ];
        let activity = Activity::from_reader(Cursor::new(build_fit(payload))).unwrap();

        assert_eq!(activity.sessions.len(), 1);
        let s = &activity.sessions[0];
        assert_eq!(s.sport, Some(2));
        assert!((s.total_elapsed_time.unwrap() - 3600.0).abs() < 0.01);
        assert!((s.total_distance.unwrap() - 40000.0).abs() < 0.01);
    }

    #[test]
    fn test_sport_helper_returns_first_session() {
        // Two session records from one definition; sport() must return the first one's value.
        #[rustfmt::skip]
        let payload = vec![
            0x40, 0x00, 0x00, 0x12, 0x00, 0x01,
            0x05, 0x01, 0x00,  // field 5 (sport): Enum
            0x00, 0x01,        // session 1: sport = 1
            0x00, 0x02,        // session 2: sport = 2
        ];
        let activity = Activity::from_reader(Cursor::new(build_fit(payload))).unwrap();

        assert_eq!(activity.sessions.len(), 2);
        assert_eq!(activity.sessions[0].sport, Some(1));
        assert_eq!(activity.sessions[1].sport, Some(2));
        assert!(matches!(activity.sport(), Some(Sport::Running)));
    }

    #[test]
    fn test_total_elapsed_time_sums_sessions() {
        // Two sessions of 3600s each → total 7200s.
        #[rustfmt::skip]
        let payload = vec![
            0x40, 0x00, 0x00, 0x12, 0x00, 0x01,
            0x07, 0x04, 0x86,               // field 7 (total_elapsed_time): Uint32
            0x00, 0x80, 0xEE, 0x36, 0x00,   // session 1: 3_600_000 ms
            0x00, 0x80, 0xEE, 0x36, 0x00,   // session 2: 3_600_000 ms
        ];
        let activity = Activity::from_reader(Cursor::new(build_fit(payload))).unwrap();

        assert_eq!(activity.sessions.len(), 2);
        assert!((activity.total_elapsed_time().unwrap() - 7200.0).abs() < 0.01);
    }

    #[test]
    fn test_helpers_return_none_with_no_sessions() {
        let activity = Activity::default();
        assert!(activity.sport().is_none());
        assert!(activity.total_elapsed_time().is_none());
        assert!(activity.total_distance().is_none());
    }

    #[test]
    fn test_record_position_semicircle_conversion() {
        // position_lat =  1_073_741_824 semicircles →  90.0° (0x40000000 LE: 00 00 00 40)
        // position_long = -1_073_741_824 semicircles → -90.0° (0xC0000000 LE: 00 00 00 C0)
        #[rustfmt::skip]
        let payload = vec![
            // Definition: local=0, LE, global=20 (record), 2 fields; Sint32=0x85
            0x40, 0x00, 0x00, 0x14, 0x00, 0x02,
            0x00, 0x04, 0x85,           // field 0 (position_lat): Sint32
            0x01, 0x04, 0x85,           // field 1 (position_long): Sint32
            // Data record
            0x00,
            0x00, 0x00, 0x00, 0x40,     // position_lat  =  1_073_741_824
            0x00, 0x00, 0x00, 0xC0,     // position_long = -1_073_741_824 (two's complement)
        ];
        let activity = Activity::from_reader(Cursor::new(build_fit(payload))).unwrap();

        assert_eq!(activity.records.len(), 1);
        let rec = &activity.records[0];
        assert!((rec.position_lat.unwrap() - 90.0).abs() < 1e-6);
        assert!((rec.position_long.unwrap() - (-90.0)).abs() < 1e-6);
    }

    #[test]
    fn test_file_id_parsed() {
        // FileId (global=0): manufacturer=1, product=2, time_created=1000 (0x3E8 → LE E8 03 00 00)
        #[rustfmt::skip]
        let payload = vec![
            0x40, 0x00, 0x00, 0x00, 0x00, 0x03,
            0x01, 0x02, 0x84,           // field 1 (manufacturer): Uint16
            0x02, 0x02, 0x84,           // field 2 (product): Uint16
            0x04, 0x04, 0x86,           // field 4 (time_created): Uint32
            0x00,
            0x01, 0x00,                 // manufacturer = 1
            0x02, 0x00,                 // product = 2
            0xE8, 0x03, 0x00, 0x00,     // time_created = 1000
        ];
        let activity = Activity::from_reader(Cursor::new(build_fit(payload))).unwrap();

        let fid = activity.file_id.unwrap();
        assert_eq!(fid.manufacturer, Some(1));
        assert_eq!(fid.product, Some(2));
        assert_eq!(fid.time_created, Some(1000));
    }

    #[test]
    fn test_event_and_device_info_collected() {
        // Event (global=21): timestamp=100, event=1, data=42
        // DeviceInfo (global=23): timestamp=200, manufacturer=5
        #[rustfmt::skip]
        let payload = vec![
            // Event definition: local=0, global=21
            0x40, 0x00, 0x00, 0x15, 0x00, 0x04,
            0xFD, 0x04, 0x86,  // field 253 (timestamp): Uint32
            0x00, 0x01, 0x00,  // field 0 (event): Enum
            0x01, 0x01, 0x00,  // field 1 (event_type): Enum
            0x03, 0x04, 0x86,  // field 3 (data): Uint32
            // Event data record
            0x00,
            0x64, 0x00, 0x00, 0x00,  // timestamp = 100
            0x01,                    // event = 1
            0x00,                    // event_type = 0
            0x2A, 0x00, 0x00, 0x00,  // data = 42
            // DeviceInfo definition: local=1, global=23
            0x41, 0x00, 0x00, 0x17, 0x00, 0x02,
            0xFD, 0x04, 0x86,  // field 253 (timestamp): Uint32
            0x02, 0x02, 0x84,  // field 2 (manufacturer): Uint16
            // DeviceInfo data record
            0x01,
            0xC8, 0x00, 0x00, 0x00,  // timestamp = 200
            0x05, 0x00,              // manufacturer = 5
        ];
        let activity = Activity::from_reader(Cursor::new(build_fit(payload))).unwrap();

        assert_eq!(activity.events.len(), 1);
        let ev = &activity.events[0];
        assert_eq!(ev.timestamp, Some(100));
        assert_eq!(ev.event, Some(1));
        assert_eq!(ev.data, Some(42));

        assert_eq!(activity.device_infos.len(), 1);
        let di = &activity.device_infos[0];
        assert_eq!(di.timestamp, Some(200));
        assert_eq!(di.manufacturer, Some(5));
    }

    #[test]
    fn test_unknown_message_types_ignored() {
        // A message with global=999 (unknown) should be silently skipped.
        #[rustfmt::skip]
        let payload = vec![
            0x40, 0x00, 0x00, 0xE7, 0x03, 0x01,  // global = 999 (0x03E7 LE)
            0x00, 0x04, 0x86,                      // one Uint32 field
            0x00, 0x01, 0x00, 0x00, 0x00,          // data record
        ];
        let activity = Activity::from_reader(Cursor::new(build_fit(payload))).unwrap();

        assert!(activity.file_id.is_none());
        assert!(activity.sessions.is_empty());
        assert!(activity.records.is_empty());
        assert!(activity.laps.is_empty());
        assert!(activity.events.is_empty());
        assert!(activity.device_infos.is_empty());
    }
}
