use chrono::DateTime;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct RaceControlEvent {
    pub category: String,
    pub date: DateTime<chrono::Utc>,
    pub driver_number: Option<i32>,
    pub flag: Option<String>,
    pub lap_number: Option<i32>,
    pub meeting_key: Option<i32>,
    pub message: String,
    pub qualifying_phase: Option<i32>,
    pub scope: Option<String>,
    pub sector: Option<i32>,
    pub session_key: i32,
}

#[derive(Deserialize, Debug)]
pub struct SessionFull {
    pub circuit_key: i32,
    pub circuit_short_name: String,
    pub country_code: String,
    pub country_key: i16,
    pub country_name: String,
    pub date_end: DateTime<chrono::Utc>,
    pub date_start: DateTime<chrono::Utc>,
    pub gmt_offset: String,
    pub location: String,
    pub meeting_key: i32,
    pub session_key: Option<i32>,
    pub session_name: String,
    pub session_type: String,
    pub year: i32,
}

#[derive(Deserialize, Debug)]
pub struct MeetingFull {
    pub meeting_key: i32,
    pub meeting_name: String,
    pub location: String,
    pub country_key: i16,
    pub country_code: String,
    pub country_name: String,
    pub circuit_key: i32,
    pub circuit_short_name: String,
    pub gmt_offset: String,
    pub date_start: DateTime<chrono::Utc>,
    pub date_end: DateTime<chrono::Utc>,
    pub year: i32,
}
