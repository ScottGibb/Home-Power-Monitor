CREATE TABLE IF NOT EXISTS devices (
    id BIGINT PRIMARY KEY,
    -- Manually passed integer ID (1, 2, 3...)
    name TEXT NOT NULL,
    -- e.g. "Main Panel"
    location TEXT,
    -- e.g. "Utility Room" (optional)
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);