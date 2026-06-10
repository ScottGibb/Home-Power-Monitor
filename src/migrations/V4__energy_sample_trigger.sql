-- V4__energy_sample_trigger.sql

-- Create the automation trigger function
CREATE OR REPLACE FUNCTION calculate_energy_sample()
RETURNS TRIGGER AS $$
BEGIN
    INSERT INTO energy_samples (
        device_id,
        start_raw_reading_id,
        end_raw_reading_id,
        duration_seconds,
        energy_wh
    )
    SELECT
        prev.device_id,
        prev.id AS start_raw_reading_id,
        NEW.id AS end_raw_reading_id,
        EXTRACT(EPOCH FROM (NEW.measured_at - prev.measured_at)) AS duration_seconds,
        (NEW.positive_active_energy - prev.positive_active_energy) AS energy_wh
    FROM raw_readings prev
    WHERE prev.device_id = NEW.device_id
      AND prev.measured_at < NEW.measured_at
    ORDER BY prev.measured_at DESC
    LIMIT 1
    ON CONFLICT (device_id, start_raw_reading_id, end_raw_reading_id) DO NOTHING;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Bind the trigger to the raw_readings table
CREATE TRIGGER trigger_after_raw_reading_insert
    AFTER INSERT ON raw_readings
    FOR EACH ROW
    EXECUTE FUNCTION calculate_energy_sample();
