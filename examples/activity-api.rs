use rust_fit::Activity;
use std::{env, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        panic!("must provide a file name to read");
    }

    let activity = Activity::from_path(&args[1])?;

    if let Some(fid) = &activity.file_id {
        println!(
            "File: manufacturer={} product={} created={}",
            fid.manufacturer.unwrap_or(0),
            fid.product.unwrap_or(0),
            fid.time_created.unwrap_or(0),
        );
    }

    println!(
        "Activity: sport={:?} elapsed={:.2}min distance={:.2}km",
        activity.sport(),
        activity.total_elapsed_time().unwrap_or(0.0) / 60.0,
        activity.total_distance().unwrap_or(0.0) / 1000.0,
    );

    for (i, session) in activity.sessions.iter().enumerate() {
        println!(
            "  Session {}: sport={:?} elapsed={:.2}min dist={:.2}km calories={} avg_hr={} avg_speed={:.2}m/s",
            i + 1,
            session.sport_enum(),
            session.total_elapsed_time.unwrap_or(0.0) / 60.0,
            session.total_distance.unwrap_or(0.0) / 1000.0,
            session.total_calories.unwrap_or(0),
            session.avg_heart_rate.unwrap_or(0),
            session.avg_speed.unwrap_or(0.0),
        );
    }

    println!("Laps: {}", activity.laps.len());
    for (i, lap) in activity.laps.iter().enumerate() {
        println!(
            "  Lap {}: elapsed={:.2}min dist={:.2}km avg_hr={}",
            i + 1,
            lap.total_elapsed_time.unwrap_or(0.0) / 60.0,
            lap.total_distance.unwrap_or(0.0) / 1000.0,
            lap.avg_heart_rate.unwrap_or(0),
        );
    }

    println!("Records: {}", activity.records.len());
    for rec in activity.records.iter().take(3) {
        println!(
            "  ts={} lat={} long={} hr={} alt={:.1}m speed={:.2}m/s",
            rec.timestamp.unwrap_or(0),
            rec.position_lat.map_or("?".into(), |v| format!("{:.5}", v)),
            rec.position_long.map_or("?".into(), |v| format!("{:.5}", v)),
            rec.heart_rate.unwrap_or(0),
            rec.altitude.unwrap_or(0.0),
            rec.speed.unwrap_or(0.0),
        );
    }
    if activity.records.len() > 3 {
        println!("  ... ({} more)", activity.records.len() - 3);
    }

    Ok(())
}
