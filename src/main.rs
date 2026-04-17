use f1_analytics::db::{create_pool, populate_meeting, populate_safety_car, populate_session, get_safety_car_distribution, populate_all_meetings};
use f1_analytics::stats::calculate_conditional_probability;
use std::env;
use sqlx::error::BoxDynError;

fn parse_args() -> Result<Command, BoxDynError> {
    let mut args = env::args().skip(1);

    match (args.next(), args.next()) {
        (None, None) => Ok(Command::Help),
        (Some(cmd), None) if cmd == "analyze" => Ok(Command::Analyze),
        (Some(cmd), None) if cmd == "populate-all-meetings" => {
            Err("populate-all-meetings requires a <year> argument".into())
        }
        (Some(cmd), Some(year)) if cmd == "populate-all-meetings" => {
            Ok(Command::PopulateAllMeetings(year.parse()?))
        }
        (Some(cmd), Some(key)) if cmd == "populate-session" => {
            Ok(Command::PopulateSession(key.parse()?))
        }
        (Some(cmd), Some(key)) if cmd == "populate-meeting" => {
            Ok(Command::PopulateMeeting(key.parse()?))
        }
        (Some(cmd), Some(key)) if cmd == "populate-safety-car" => {
            Ok(Command::PopulateSafetyCar(key.parse()?))
        }
        (Some(cmd), Some(key)) if cmd == "populate-all" => {
            Ok(Command::PopulateAllMeetings(key.parse()?))
        }
        (Some(cmd), _) => Err(format!(
            "Unknown command: {cmd}\n\n\
            Usage:\n\
              f1_analytics populate-session <key>      — fetch session + meeting from API and insert\n\
              f1_analytics populate-meeting <key>      — fetch all sessions for a meeting and insert\n\
              f1_analytics populate-safety-car <key>   — fetch safety car events for a session\n\
              f1_analytics populate-all-meetings <yr>  — fetch all meetings from a given year\n\
              f1_analytics analyze                     — show safety car probability analysis\n\
              f1_analytics                              — show this help"
        )
        .into()),
        _ => Err("Missing command argument".into()),
    }
}

enum Command {
    Help,
    PopulateSession(i32),
    PopulateMeeting(i32),
    PopulateSafetyCar(i32),
    PopulateAllMeetings(i32),
    Analyze,
}

#[tokio::main]
async fn main() -> Result<(), BoxDynError> {
    let command = parse_args()?;

    match command {
        Command::Help => {
            println!(
                "Usage:\n\
                  f1_analytics populate-session <key>      — fetch session + meeting from API and insert\n\
                  f1_analytics populate-meeting <key>      — fetch all sessions for a meeting and insert\n\
                  f1_analytics populate-safety-car <key>   — fetch safety car events for a session\n\
                  f1_analytics populate-all-meetings <yr>  — fetch all meetings from a given year\n\
                  f1_analytics analyze                     — show safety car probability analysis\n\
                  f1_analytics                              — show this help"
            );
            return Ok(());
        }
        _ => {}
    }

    dotenvy::dotenv().ok();
    let user = env::var("DB_USER").expect("DB_USER not set");
    let password = env::var("DB_PASSWORD").expect("DB_PASSWORD not set");
    let name = env::var("DB_NAME").expect("DB_NAME not set");
    let url = format!("postgres://{user}:{password}@localhost:5432/{name}");
    let pool = create_pool(&url).await?;
    println!("Connected to database");

    match command {
        Command::PopulateSession(session_key) => {
            let summary = populate_session(&pool, session_key).await?;
            println!(
                "Summary: {} meetings, {} sessions, {} events inserted",
                summary.meetings_inserted, summary.sessions_inserted, summary.events_inserted
            );
        }
        Command::PopulateMeeting(meeting_key) => {
            let summary = populate_meeting(&pool, meeting_key).await?;
            println!(
                "Summary: {} meetings, {} sessions, {} events inserted",
                summary.meetings_inserted, summary.sessions_inserted, summary.events_inserted
            );
        }
        Command::PopulateSafetyCar(session_key) => {
            let summary = populate_safety_car(&pool, session_key).await?;
            println!(
                "Summary: {} meetings, {} sessions, {} events inserted",
                summary.meetings_inserted, summary.sessions_inserted, summary.events_inserted
            );
        }
        Command::PopulateAllMeetings(year) => {
            let summary = populate_all_meetings(&pool, year).await?;
            println!(
                "Summary: {} meetings, {} sessions, {} events inserted",
                summary.meetings_inserted, summary.sessions_inserted, summary.events_inserted
            );
        }
        Command::Analyze => {
            let categories = get_safety_car_distribution(&pool).await?;

            println!("\n┌─────────────┬───────┐");
            println!("│ SC Count    │ Races │");
            println!("├─────────────┼───────┤");
            for cat in &categories {
                println!("│ {:<11} │ {:>5} │", cat.category, cat.count);
            }
            println!("└─────────────┴───────┘");

            let prob = calculate_conditional_probability(categories);

            println!("\nTotal races analyzed: {}", prob.total_races);
            println!(
                "P(≥2 SC | ≥1 SC) = {:.1}%",
                prob.probability_of_another * 100.0
            );
            println!(
                "In other words: of races that had at least 1 safety car,\n\
                 {:.1}% went on to have 2 or more.",
                prob.probability_of_another * 100.0
            );
        }
        Command::Help => unreachable!(),
    }

    Ok(())
}
