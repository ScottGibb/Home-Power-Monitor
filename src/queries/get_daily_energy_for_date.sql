SELECT
    COALESCE(SUM(energy_wh), 0.0) :: real AS "energy_wh!"
FROM
    daily_energies
WHERE
    device_id = $1
    AND date = $2;