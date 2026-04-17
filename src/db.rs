use crate::requests::{RaceControlEvent, SessionFull, MeetingFull};
use sqlx::{
    PgPool, Postgres,
    error::BoxDynError,
    pool::PoolOptions,
    postgres::PgQueryResult,
};
use std::{ops::AddAssign, time::Duration};
use tokio::time::sleep;

// ─── Summary ───────────────────────────────────────────────────────────────

#[derive(Default, Clone, Copy, Debug)]
pub struct PopulateSummary {
    pub meetings_inserted: u64,
    pub sessions_inserted: u64,
    pub events_inserted: u64,
}

impl AddAssign for PopulateSummary {
    fn add_assign(&mut self, rhs: Self) {
        self.meetings_inserted += rhs.meetings_inserted;
        self.sessions_inserted += rhs.sessions_inserted;
        self.events_inserted += rhs.events_inserted;
    }
}

// ─── Connection ────────────────────────────────────────────────────────────

pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PoolOptions::<Postgres>::new()
        .max_lifetime(Some(Duration::from_secs(30 * 60)))
        .idle_timeout(Some(Duration::from_secs(10 * 60)))
        .max_connections(5)
        .connect(database_url)
        .await
}

// ─── Insert helpers ────────────────────────────────────────────────────────

pub async fn insert_event(
    pool: &PgPool,
    event: &RaceControlEvent,
) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query!(
        "
        INSERT INTO events (session_key, category, message, lap_number, event_date)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (session_key, event_date, message) DO NOTHING
        ",
        event.session_key,
        event.category,
        event.message,
        event.lap_number,
        event.date,
    )
    .execute(pool)
    .await
}

pub async fn insert_session(
    pool: &PgPool,
    session: &SessionFull,
) -> Result<PgQueryResult, sqlx::Error> {
    let session_key = session.session_key.unwrap_or(0);
    sqlx::query!(
        "
        INSERT INTO sessions (session_key, meeting_key, name, type, start_date, end_date)
        VALUES ($1, $2, $3, $4, $5, $6)
        ON CONFLICT (session_key) DO NOTHING
        ",
        session_key,
        session.meeting_key,
        session.session_name,
        session.session_type,
        session.date_start,
        session.date_end,
    )
    .execute(pool)
    .await
}

pub async fn insert_meeting_from_session(
    pool: &PgPool,
    meeting: &SessionFull,
) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query!(
        "
        INSERT INTO meetings (meeting_key, name, year, country)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (meeting_key) DO NOTHING
        ",
        meeting.meeting_key,
        meeting.session_name,
        meeting.year,
        meeting.country_name,
    )
    .execute(pool)
    .await
}

pub async fn insert_meeting(
    pool: &PgPool,
    meeting: &MeetingFull,
) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query!(
        "
        INSERT INTO meetings (meeting_key, name, year, country)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (meeting_key) DO NOTHING
        ",
        meeting.meeting_key,
        meeting.meeting_name,
        meeting.year,
        meeting.country_name,
    )
    .execute(pool)
    .await
}

// ─── Population ────────────────────────────────────────────────────────────

pub async fn populate_session(
    pool: &PgPool,
    session_key: i32,
) -> Result<PopulateSummary, BoxDynError> {
    const URL: &str = "https://api.openf1.org/v1/sessions?session_key=";
    let sessions: Vec<SessionFull> =
        reqwest::get(format!("{URL}{session_key}")).await?.json().await?;

    let Some(first) = sessions.iter().find(|s| s.session_key.is_some()) else {
        return Err(format!("No session found for key {session_key}").into());
    };

    let mut summary = PopulateSummary::default();

    insert_meeting_from_session(pool, first).await?;
    summary.meetings_inserted += 1;

    for session in sessions.iter().filter(|s| s.session_key.is_some()) {
        insert_session(pool, session).await?;
        summary.sessions_inserted += 1;
    }

    Ok(summary)
}

pub async fn populate_safety_car(
    pool: &PgPool,
    session_key: i32,
) -> Result<PopulateSummary, BoxDynError> {
    let exists = sqlx::query!(
        "SELECT 1 AS exists FROM sessions WHERE session_key = $1",
        session_key
    )
    .fetch_optional(pool)
    .await?
    .is_some();

    if !exists {
        println!("Session {session_key} not in DB, populating first...");
        populate_session(pool, session_key).await?;
    }

    const URL: &str =
        "https://api.openf1.org/v1/race_control?category=SafetyCar&session_key=";
    let events: Vec<RaceControlEvent> =
        reqwest::get(format!("{URL}{session_key}")).await?.json().await?;

    let mut events_inserted = 0u64;
    for event in &events {
        let result = insert_event(pool, event).await?;
        events_inserted += result.rows_affected();
    }

    println!(
        "Fetched {} safety car events, inserted {events_inserted}",
        events.len()
    );

    Ok(PopulateSummary {
        meetings_inserted: 0,
        sessions_inserted: 0,
        events_inserted,
    })
}

pub async fn populate_meeting(
    pool: &PgPool,
    meeting_key: i32,
) -> Result<PopulateSummary, BoxDynError> {
    const URL: &str = "https://api.openf1.org/v1/sessions?meeting_key=";
    let sessions: Vec<SessionFull> =
        reqwest::get(format!("{URL}{meeting_key}")).await?.json().await?;

    let mut summary = PopulateSummary::default();
    for session in sessions.iter().filter(|s| s.session_key.is_some()) {
        let result = populate_session(pool, session.session_key.unwrap()).await?;
        summary += result;
        sleep(Duration::from_millis(500)).await; // rate limit
    }
    Ok(summary)
}

pub async fn populate_all_meetings(
    pool: &PgPool,
    year: i32,
) -> Result<PopulateSummary, BoxDynError> {
    const URL: &str = "https://api.openf1.org/v1/meetings";
    let meetings: Vec<MeetingFull> =
        reqwest::get(format!("{URL}?year={year}")).await?.json().await?;

    let mut summary = PopulateSummary::default();
    for meeting in &meetings {
        insert_meeting(pool, meeting).await?;
        summary.meetings_inserted += 1;

        // Fetch all sessions for this meeting
        let sessions: Vec<SessionFull> =
            reqwest::get(format!("https://api.openf1.org/v1/sessions?meeting_key={}", meeting.meeting_key))
                .await?
                .json()
                .await?;

        for session in sessions.iter().filter(|s| s.session_key.is_some()) {
            insert_session(pool, session).await?;
            summary.sessions_inserted += 1;
        }

        sleep(Duration::from_millis(500)).await; // rate limit
    }
    Ok(summary)
}

// ─── Analytics queries ─────────────────────────────────────────────────────

#[derive(Debug)]
pub struct SCRaceCategory {
    pub category: String,
    pub count: i64,
}

pub async fn get_safety_car_distribution(
    pool: &PgPool,
) -> Result<Vec<SCRaceCategory>, BoxDynError> {
    let rows = sqlx::query!(
        "
        WITH race_sc_counts AS (
            SELECT
                s.meeting_key,
                m.name AS race_name,
                m.year,
                COUNT(e.id) AS sc_count
            FROM sessions s
            JOIN meetings m ON s.meeting_key = m.meeting_key
            LEFT JOIN events e
                ON e.session_key = s.session_key AND e.category = 'SafetyCar'
            WHERE s.type = 'Race'
            GROUP BY s.meeting_key, m.name, m.year
        ),
        categorized AS (
            SELECT
                CASE
                    WHEN sc_count = 0 THEN '0'
                    WHEN sc_count = 1 THEN '1'
                    WHEN sc_count = 2 THEN '2'
                    ELSE '3+'
                END AS category,
                COUNT(*) AS count
            FROM race_sc_counts
            GROUP BY category
        )
        SELECT category, count FROM categorized ORDER BY category
        "
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| SCRaceCategory {
            category: r.category.unwrap_or_default(),
            count: r.count.unwrap_or(0),
        })
        .collect())
}
