CREATE OR REPLACE FUNCTION calculate_energy_sample()
RETURNS TRIGGER AS $$
DECLARE
    prev_id BIGINT;
    prev_measured_at TIMESTAMPTZ;
    duration_sec DOUBLE PRECISION;
    calculated_wh REAL;
BEGIN
    -- 1. Find the previous reading's details
    SELECT id, measured_at
    INTO prev_id, prev_measured_at
    FROM raw_readings
    WHERE device_id = NEW.device_id
      AND measured_at < NEW.measured_at
    ORDER BY measured_at DESC
    LIMIT 1;

    -- 2. If a previous reading exists, calculate the energy based on NEW power
    IF prev_id IS NOT NULL THEN
        -- Calculate time difference in seconds
        duration_sec := EXTRACT(EPOCH FROM (NEW.measured_at - prev_measured_at));
        
        -- Prevent division by zero if timestamps match exactly
        IF duration_sec > 0 THEN
            -- Math: Current Power * Hours Elapsed
            calculated_wh := NEW.active_power * (duration_sec / 3600.0);

            -- 3. Insert into energy_samples
            INSERT INTO energy_samples (
                device_id,
                start_raw_reading_id,
                end_raw_reading_id,
                duration_seconds,
                energy_wh
            )
            VALUES (
                NEW.device_id,
                prev_id,
                NEW.id,
                duration_sec,
                calculated_wh
            )
            ON CONFLICT (device_id, start_raw_reading_id, end_raw_reading_id) DO NOTHING;
        END IF;
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trigger_after_raw_reading_insert ON raw_readings;

CREATE TRIGGER trigger_after_raw_reading_insert
    AFTER INSERT ON raw_readings
    FOR EACH ROW
    EXECUTE FUNCTION calculate_energy_sample();
