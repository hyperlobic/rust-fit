use std::{collections::HashMap, io::Read};

use log::debug;

use crate::protocol::reader::Reader as ProtocolReader;
use crate::{
    error::{Error, Result},
    protocol::{Data, DataField, DataMessage, DefinitionMessage, FileHeader, TIMESTAMP_FIELD_DEF_NUM},
};

pub struct Reader<T> {
    reader: ProtocolReader<T>,
    file_header: Option<FileHeader>,
    definitions: HashMap<u8, DefinitionMessage>,
    validate_crc: bool,
    eof: bool,
    last_timestamp: Option<u32>,
}

impl<T: Read> Reader<T> {
    pub fn from_reader(reader: T) -> Self {
        Self {
            reader: ProtocolReader::new(reader),
            file_header: None,
            definitions: HashMap::new(),
            validate_crc: true,
            eof: false,
            last_timestamp: None,
        }
    }

    fn open_file(&mut self) -> Result<()> {
        if self.validate_crc {
            self.reader.set_crc_enabled(true)
        }
        self.file_header = match self.reader.read_fit_header() {
            Ok(header) => Some(header),
            Err(error) => Err(error)?,
        };

        Ok(())
    }

    /// Computes the absolute timestamp from the last known timestamp and a 5-bit offset.
    /// The offset replaces the lower 5 bits; if the result would go backwards, add 32 seconds.
    fn apply_timestamp_offset(last_ts: u32, offset: u8) -> u32 {
        let ts = (last_ts & !0x1Fu32) | (offset as u32);
        if ts < last_ts { ts + 32 } else { ts }
    }

    pub fn data_messages(&mut self) -> DataMessageIterator<T> {
        DataMessageIterator { reader: self }
    }

    pub fn read_data_message(&mut self) -> Result<Option<DataMessage>> {
        if self.file_header.is_none() {
            self.open_file()?
        }

        let header_ref = self.file_header.as_ref().unwrap();

        if self.eof {
            Err(Error::Eof)?
        } else if self.reader.is_eof(header_ref.file_size()) {
            self.eof = true;

            let crc = self.reader.read_crc()?;
            if self.validate_crc && crc != self.reader.crc() {
                Err(Error::Crc)?
            }
            return Ok(None);
        }

        while let Ok(record_header) = self.reader.read_record_header() {
            if record_header.is_definition() {
                let def_record = self.reader.read_definition_record_content(record_header)?;
                debug!(
                    "found a definition type {}, global type {}",
                    record_header.local_mesg_num(),
                    def_record.global_mesg_num
                );
                self.definitions.insert(def_record.local_mesg_num, def_record);
            } else if let Some(definition) = self.definitions.get(&record_header.local_mesg_num()) {
                let mut data_record = self.reader.read_data_record_content(record_header, definition)?;

                if record_header.is_compressed() {
                    if let Some(last_ts) = self.last_timestamp {
                        let offset = record_header.timestamp_offset();
                        let ts = Self::apply_timestamp_offset(last_ts, offset);
                        self.last_timestamp = Some(ts);
                        data_record.fields.insert(TIMESTAMP_FIELD_DEF_NUM, DataField {
                            field_def_num: TIMESTAMP_FIELD_DEF_NUM,
                            data: Data::Uint32(ts),
                        });
                    }
                } else if let Some(&Data::Uint32(ts)) = data_record.data(TIMESTAMP_FIELD_DEF_NUM) {
                    self.last_timestamp = Some(ts);
                }

                return Ok(Some(data_record));
            } else {
                Err(Error::MissingDefinition {
                    stream_pos: self.reader.position(),
                    local_msg_type: record_header.local_mesg_num(),
                })?
            }
        }

        Err(Error::ReadRecord("failed to find a record".to_string()))?
    }
}

pub struct DataMessageIterator<'a, T> {
    reader: &'a mut Reader<T>,
}

impl<'a, T: Read> Iterator for DataMessageIterator<'a, T> {
    type Item = Result<DataMessage>;

    fn next(&mut self) -> Option<Self::Item> {
        let data_record = self.reader.read_data_message();

        match data_record {
            Err(err) => Some(Err(err)),
            Ok(Some(data)) => Some(Ok(data)),
            Ok(None) => None,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::Cursor;

    fn fit_crc(data: &[u8]) -> u16 {
        const CRC_TABLE: [u16; 16] = [
            0x0000, 0xCC01, 0xD801, 0x1400, 0xF001, 0x3C00, 0x2800, 0xE401, 0xA001, 0x6C00, 0x7800, 0xB401, 0x5000,
            0x9C01, 0x8801, 0x4400,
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

    #[test]
    fn test_apply_timestamp_offset() {
        type R = Reader<Cursor<Vec<u8>>>;
        // Basic advance: 100 → (96 | 5) = 101
        assert_eq!(R::apply_timestamp_offset(100, 5), 101);
        // No rollover: 101 → (96 | 10) = 106
        assert_eq!(R::apply_timestamp_offset(101, 10), 106);
        // Rollover: 106 lower-5 = 10, offset 3 < 10 → (96 | 3) + 32 = 131
        assert_eq!(R::apply_timestamp_offset(106, 3), 131);
        // Same lower bits: no advance
        assert_eq!(R::apply_timestamp_offset(100, 4), 100);
    }

    #[test]
    fn test_compressed_timestamps() {
        #[rustfmt::skip]
        let mut bytes: Vec<u8> = vec![
            // FIT header: header_size=14, data_size=27
            0x0E, 0x10, 0x00, 0x00, 0x1B, 0x00, 0x00, 0x00, 0x2E, 0x46, 0x49, 0x54, 0x00, 0x00,
            // Definition: local=0, global=20 (record), 1 field: 253/Uint32
            0x40, 0x00, 0x00, 0x14, 0x00, 0x01, 0xFD, 0x04, 0x86,
            // Normal data: local=0, timestamp=100
            0x00, 0x64, 0x00, 0x00, 0x00,
            // Redefine local=0: 1 field, 3/Uint8 (heart_rate)
            0x40, 0x00, 0x00, 0x14, 0x00, 0x01, 0x03, 0x01, 0x02,
            // Compressed: local=0, offset=5, heart_rate=80  →  ts=(96|5)=101
            0x85, 0x50,
            // Compressed: local=0, offset=10, heart_rate=81  →  ts=(96|10)=106
            0x8A, 0x51,
        ];
        let crc = fit_crc(&bytes);
        bytes.extend_from_slice(&crc.to_le_bytes());

        let mut reader = Reader::from_reader(Cursor::new(bytes));
        let messages: Vec<DataMessage> = reader.data_messages().collect::<Result<Vec<_>>>().unwrap();

        assert_eq!(messages.len(), 3);
        assert_eq!(messages[0].data(253), Some(&Data::Uint32(100)));
        assert_eq!(messages[1].data(3), Some(&Data::Uint8(80)));
        assert_eq!(messages[1].data(253), Some(&Data::Uint32(101)));
        assert_eq!(messages[2].data(3), Some(&Data::Uint8(81)));
        assert_eq!(messages[2].data(253), Some(&Data::Uint32(106)));
    }

    #[test]
    fn test_read_file() {
        // activity_truncated.fit
        let data: [u8; 0x115] = [
            0x0E, 0x10, 0x57, 0x08, 0x05, 0x01, 0x00, 0x00, 0x2E, 0x46, 0x49, 0x54, 0x66, 0x21, 0x40, 0x00, 0x00, 0x00,
            0x00, 0x04, 0x00, 0x01, 0x00, 0x01, 0x02, 0x84, 0x02, 0x02, 0x84, 0x04, 0x04, 0x86, 0x00, 0x04, 0x0F, 0x00,
            0x01, 0x00, 0x12, 0x07, 0xE6, 0x29, 0x40, 0x00, 0x00, 0x15, 0x00, 0x05, 0xFD, 0x04, 0x86, 0x00, 0x01, 0x00,
            0x01, 0x01, 0x00, 0x03, 0x04, 0x86, 0x04, 0x01, 0x02, 0x00, 0x12, 0x07, 0xE6, 0x29, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x14, 0x00, 0x04, 0xFD, 0x04, 0x86, 0x02, 0x02, 0x84, 0x05, 0x04, 0x86,
            0x06, 0x02, 0x84, 0x00, 0x12, 0x07, 0xE6, 0x29, 0x33, 0x0F, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x13,
            0x07, 0xE6, 0x29, 0x33, 0x0F, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x14, 0x07, 0xE6, 0x29, 0x33, 0x0F,
            0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x15, 0x07, 0xE6, 0x29, 0x33, 0x0F, 0x15, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x16, 0x07, 0xE6, 0x29, 0x33, 0x0F, 0x1C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x17, 0x07, 0xE6,
            0x29, 0x33, 0x0F, 0x23, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x07, 0xE6, 0x29, 0x33, 0x0F, 0x29, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x19, 0x07, 0xE6, 0x29, 0x33, 0x0F, 0x72, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x1A, 0x07, 0xE6, 0x29, 0x33, 0x0F, 0xB9, 0x00, 0x00, 0x00, 0x5C, 0x00, 0x00, 0x1B, 0x07, 0xE6, 0x29, 0x33,
            0x0F, 0x13, 0x01, 0x00, 0x00, 0x98, 0x00, 0x00, 0x1C, 0x07, 0xE6, 0x29, 0x33, 0x0F, 0x5F, 0x01, 0x00, 0x00,
            0xD1, 0x00, 0x00, 0x1D, 0x07, 0xE6, 0x29, 0x33, 0x0F, 0xA6, 0x01, 0x00, 0x00, 0x06, 0x01, 0x00, 0x1E, 0x07,
            0xE6, 0x29, 0x33, 0x0F, 0xED, 0x01, 0x00, 0x00, 0x33, 0x01, 0x00, 0x1F, 0x07, 0xE6, 0x29, 0x33, 0x0F, 0x3D,
            0x02, 0x00, 0x00, 0x70, 0x01, 0xB8, 0xCC,
        ];

        let mut reader = Reader::from_reader(Cursor::new(&data));

        let data: Vec<DataMessage> = reader.data_messages().collect::<Result<Vec<DataMessage>>>().unwrap();

        assert_eq!(data.len(), 16);
    }

    #[test]
    fn test_read_file_with_dev_data() {
        // DeveloperData.fit
        let data: [u8; 0xB2] = [
            0x0E, 0x20, 0x68, 0x06, 0xA2, 0x00, 0x00, 0x00, 0x2E, 0x46, 0x49, 0x54, 0xBE, 0xD0, 0x40, 0x00, 0x01, 0x00,
            0x00, 0x04, 0x01, 0x02, 0x84, 0x00, 0x01, 0x00, 0x02, 0x02, 0x84, 0x03, 0x04, 0x8C, 0x00, 0x00, 0x0F, 0x04,
            0x23, 0x29, 0x00, 0x00, 0x06, 0xA5, 0x40, 0x00, 0x01, 0x00, 0xCF, 0x02, 0x01, 0x10, 0x0D, 0x03, 0x01, 0x02,
            0x00, 0x01, 0x01, 0x02, 0x03, 0x05, 0x08, 0x0D, 0x15, 0x22, 0x37, 0x59, 0x90, 0xE9, 0x79, 0x62, 0xDB, 0x00,
            0x40, 0x00, 0x01, 0x00, 0xCE, 0x05, 0x00, 0x01, 0x02, 0x01, 0x01, 0x02, 0x02, 0x01, 0x02, 0x03, 0x11, 0x07,
            0x08, 0x0A, 0x07, 0x00, 0x00, 0x00, 0x01, 0x64, 0x6F, 0x75, 0x67, 0x68, 0x6E, 0x75, 0x74, 0x73, 0x5F, 0x65,
            0x61, 0x72, 0x6E, 0x65, 0x64, 0x00, 0x64, 0x6F, 0x75, 0x67, 0x68, 0x6E, 0x75, 0x74, 0x73, 0x00, 0x60, 0x00,
            0x01, 0x00, 0x14, 0x04, 0x03, 0x01, 0x02, 0x04, 0x01, 0x02, 0x05, 0x04, 0x86, 0x06, 0x02, 0x84, 0x01, 0x00,
            0x01, 0x00, 0x00, 0x8C, 0x58, 0x00, 0x00, 0xC7, 0x38, 0xB9, 0x80, 0x01, 0x00, 0x8F, 0x5A, 0x00, 0x03, 0x2C,
            0x80, 0x8E, 0x40, 0x02, 0x00, 0x90, 0x5C, 0x00, 0x05, 0xA9, 0x38, 0x8A, 0x10, 0x03, 0xD3, 0x9E,
        ];

        let mut reader = Reader::from_reader(Cursor::new(&data));

        let data: Vec<DataMessage> = reader.data_messages().collect::<Result<Vec<DataMessage>>>().unwrap();

        assert_eq!(data.len(), 6);
    }
}
