-- V3__energy_samples.sql
-- Create the energy samples table
CREATE TABLE IF NOT EXISTS energy_samples (
    id BIGSERIAL PRIMARY KEY,
    device_id BIGINT NOT NULL REFERENCES devices(id),
    start_raw_reading_id BIGINT NOT NULL REFERENCES raw_readings(id),
    end_raw_reading_id BIGINT NOT NULL REFERENCES raw_readings(id),
    duration_seconds DOUBLE PRECISION NOT NULL,
    energy_wh REAL NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (
        device_id,
        start_raw_reading_id,
        end_raw_reading_id
    )
);

CREATE INDEX IF NOT EXISTS idx_energy_samples_device_raw_pair ON energy_samples(
    device_id,
    start_raw_reading_id,
    end_raw_reading_id
);