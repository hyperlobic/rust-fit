use rust_fit::profile::messages::{FileIdMessage, RecordMessage, SessionMessage};
use rust_fit::profile::types::{File as FileType, MesgNum, Sport};
use rust_fit::Reader;
use std::fs::File;
use std::io::BufReader;
use std::{env, error::Error};

const SEMICIRCLES_TO_DEGREES: f64 = 180.0 / (1u32 << 31) as f64;

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        panic!("must provide a file name to read");
    }

    let file = File::open(&args[1])?;
    let mut reader = Reader::from_reader(BufReader::new(file));

    for mesg in reader.data_messages() {
        let mesg = mesg?;

        match mesg.mesg_num() {
            MesgNum::FileId => {
                let msg = FileIdMessage::from_data_message(&mesg);
                let file_type = msg.type_.map(|v| FileType::from(v));
                println!("File mesg: type = {:?}", file_type);
            }
            MesgNum::Record => {
                let msg = RecordMessage::from_data_message(&mesg);

                let lat = msg.position_lat
                    .map(|v| v as f64 * SEMICIRCLES_TO_DEGREES);
                let long = msg.position_long
                    .map(|v| v as f64 * SEMICIRCLES_TO_DEGREES);

                // enhanced_altitude is populated via component expansion from altitude;
                // scale = 5, offset = 500 → meters = value / 5 - 500
                let altitude_m = msg.enhanced_altitude
                    .map(|v| v as f64 / 5.0 - 500.0);

                println!(
                    "Record: ts={} lat={} long={} hr={} alt={:.1}m",
                    msg.timestamp.unwrap_or(0),
                    lat.map_or("?".into(), |v| format!("{:.5}", v)),
                    long.map_or("?".into(), |v| format!("{:.5}", v)),
                    msg.heart_rate.unwrap_or(0),
                    altitude_m.unwrap_or(0.0),
                );
            }
            MesgNum::Session => {
                let msg = SessionMessage::from_data_message(&mesg);

                let sport = msg.sport.map(|v| Sport::from(v));
                let elapsed_min = msg.total_elapsed_time
                    .map(|v| v as f64 / 1000.0 / 60.0)
                    .unwrap_or(0.0);

                // enhanced_avg_speed populated via component expansion; scale = 1000 → m/s
                let avg_speed_ms = msg.enhanced_avg_speed
                    .map(|v| v as f64 / 1000.0);

                println!(
                    "Session: sport={:?} time={:.2}min calories={} avg_hr={} avg_speed={:.2}m/s",
                    sport,
                    elapsed_min,
                    msg.total_calories.unwrap_or(0),
                    msg.avg_heart_rate.unwrap_or(0),
                    avg_speed_ms.unwrap_or(0.0),
                );
            }
            _ => (),
        }
    }

    Ok(())
}
