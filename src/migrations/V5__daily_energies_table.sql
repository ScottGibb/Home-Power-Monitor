-- V4__create_daily_energies_table.sql

CREATE TABLE IF NOT EXISTS daily_energies (
    device_id BIGINT NOT NULL REFERENCES devices(id),
    date DATE NOT NULL,
    energy_wh DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (device_id, date)
);

-- Index to optimize querying date ranges (e.g., fetching a 30-day chart)
CREATE INDEX IF NOT EXISTS idx_daily_energies_date 
    ON daily_energies(date);