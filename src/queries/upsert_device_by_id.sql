INSERT INTO
	devices (id, name, location)
VALUES
	($1, $2, $3) ON CONFLICT (id) DO
UPDATE
SET
	name = EXCLUDED.name,
	location = EXCLUDED.location,
	updated_at = CURRENT_TIMESTAMP
WHERE
	devices.name IS DISTINCT
FROM
	EXCLUDED.name
	OR devices.location IS DISTINCT
FROM
	EXCLUDED.location;