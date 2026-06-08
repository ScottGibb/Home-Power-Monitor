CREATE TABLE IF NOT EXISTS raw_readings (
    id BIGSERIAL PRIMARY KEY,

    device_id BIGINT NOT NULL REFERENCES devices(id),

    measured_at TIMESTAMPTZ NOT NULL,

    voltage REAL NOT NULL,
    current REAL NOT NULL,
    active_power REAL NOT NULL,

    positive_active_energy REAL NOT NULL,
    negative_active_energy REAL NOT NULL,

    power_factor REAL NOT NULL,
    power_direction TEXT NOT NULL,

    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_raw_readings_device_id
    ON raw_readings(device_id);

CREATE INDEX IF NOT EXISTS idx_raw_readings_measured_at
    ON raw_readings(measured_at);

CREATE INDEX IF NOT EXISTS idx_raw_readings_device_time
    ON raw_readings(device_id, measured_at);
