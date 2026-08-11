SELECT
    COALESCE(SUM(energy_wh), 0.0) :: real AS "total_energy_wh!"
FROM
    daily_energies
WHERE
    device_id = $1
    AND EXTRACT(
        MONTH
        FROM
            date
    ) :: int = $2
    AND EXTRACT(
        YEAR
        FROM
            date
    ) :: int = $3;