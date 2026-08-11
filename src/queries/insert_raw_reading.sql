INSERT INTO
    raw_readings (
        device_id,
        measured_at,
        voltage,
        current,
        active_power,
        positive_active_energy,
        negative_active_energy,
        power_factor,
        power_direction
    )
VALUES
    ($1, $2, $3, $4, $5, $6, $7, $8, $9);