-- 1. Create the function that updates the daily totals
CREATE
OR REPLACE FUNCTION update_daily_energy() RETURNS TRIGGER AS $$ BEGIN
    INSERT INTO
        daily_energies (device_id, date, energy_wh, updated_at)
    VALUES
        (
            NEW .device_id,
            -- Converts the internal timestamp of the sample to the local date
            (NEW .created_at AT TIME ZONE 'UTC') :: date,
            NEW .energy_wh,
            CURRENT_TIMESTAMP
        ) -- If a row for this device and date already exists, add the new energy to it
        ON CONFLICT (device_id, date) DO
    UPDATE
    SET
        energy_wh = daily_energies.energy_wh + EXCLUDED.energy_wh,
        updated_at = CURRENT_TIMESTAMP;

RETURN NEW;

END;

$$ LANGUAGE plpgsql;

-- 2. Bind the trigger to run AFTER a sample is added to energy_samples
CREATE TRIGGER trigger_after_energy_sample_insert AFTER
INSERT
    ON energy_samples FOR EACH ROW EXECUTE FUNCTION update_daily_energy();