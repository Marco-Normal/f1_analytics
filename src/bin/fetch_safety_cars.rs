use std::error::Error;

use chrono::Utc;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
struct RaceControlEvent {
    category: String,
    date: chrono::DateTime<Utc>,
    driver_number: Option<i32>,
    flag: Option<String>,
    lap_number: Option<i32>,
    meeting_key: Option<i32>,
    message: String,
    qualifying_phase: Option<i32>,
    scope: Option<String>,
    sector: Option<i32>,
    session_key: i32,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let session = 9165;
    let url =
        format!("https://api.openf1.org/v1/race_control?category=SafetyCar&session_key={session}");
    //let url = "https://api.openf1.org/v1/race_control?flag=BLACK AND WHITE&driver_number=1&date>=2023-01-01&date<2023-09-01";
    dbg!(&url);
    let request: Vec<RaceControlEvent> = reqwest::get(url).await?.json().await?;
    println!("Found {} safety car events", request.len());
    for sc in request {
        println!("{sc:?}");
    }
    Ok(())
}
