pub const INSERT_RAW_READING: &str = "
	INSERT INTO raw_readings (
		device_id,
		measured_at,
		voltage,
		current,
		active_power,
		positive_active_energy,
		negative_active_energy,
		power_factor,
		power_direction
	) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
	RETURNING id, created_at
";

pub const UPSERT_DEVICE_BY_ID: &str = "
	INSERT INTO devices (id, location)
	VALUES ($1, $2)
	ON CONFLICT (id) DO UPDATE SET location = EXCLUDED.location
";
