-- Add migration script here
-- 1. Meetings (Grand Prix weekends)
CREATE TABLE meetings (
    meeting_key INT PRIMARY KEY,
    name VARCHAR(255),
    year INT,
    country VARCHAR(100)
);

-- 2. Sessions (Practice, Qualifying, Race)
CREATE TABLE sessions (
    session_key INT PRIMARY KEY,
    meeting_key INT NOT NULL,
    name VARCHAR(255),
    type VARCHAR(50), -- 'Race', 'Qualifying', etc.
    start_date TIMESTAMPTZ,
    end_date TIMESTAMPTZ,
    CONSTRAINT fk_meeting
        FOREIGN KEY(meeting_key) 
        REFERENCES meetings(meeting_key)
);

-- 3. Events (Safety Cars, Flags, etc.)
CREATE TABLE events (
    id SERIAL PRIMARY KEY,
    session_key INT NOT NULL,
    category VARCHAR(50), -- 'SafetyCar', 'Flag', etc.
    message TEXT,
    lap_number INT,
    event_date TIMESTAMPTZ NOT NULL,
    CONSTRAINT fk_session
        FOREIGN KEY(session_key) 
        REFERENCES sessions(session_key),
    -- Prevent duplicates from re-ingestion
    CONSTRAINT unique_event 
        UNIQUE(session_key, event_date, message)
);