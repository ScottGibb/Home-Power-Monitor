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

pub const DAILY_ENERGY_FOR_DATE_QUERY: &str = "
        SELECT energy_wh
        FROM daily_energies
        WHERE device_id = $1
            AND date = $2::date
        LIMIT 1
";

pub const HISTORICAL_MONTH_ENERGY_QUERY: &str = r#"
        SELECT COALESCE(SUM(energy_wh), 0.0) AS total_energy_wh
        FROM daily_energies
        WHERE device_id = $1
          AND EXTRACT(MONTH FROM date) = $2
          AND EXTRACT(YEAR FROM date) = $3;
"#;

pub const HISTORICAL_YEAR_ENERGY_QUERY: &str = r#"
        SELECT COALESCE(SUM(energy_wh), 0.0) AS total_energy_wh
        FROM daily_energies
        WHERE device_id = $1
          AND EXTRACT(YEAR FROM date) = $2;
"#;
