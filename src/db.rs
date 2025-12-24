use chrono::DateTime;
use chrono_tz::Tz;
use sqlx::PgPool;

use crate::csv::Record;

pub async fn bulk_insert_measurements(
    pool: &PgPool,
    device_id: &[u8],
    records: &[Record],
) -> anyhow::Result<()> {
    if records.is_empty() {
        return Ok(());
    }

    let device_ids: Vec<&[u8]> = vec![device_id; records.len()];
    let measured_ats: Vec<DateTime<Tz>> = records.iter().map(|r| r.measured_at).collect();
    let temperature_celsiuses: Vec<f32> = records.iter().map(|r| r.temperature_celsius).collect();
    let humidity_percents: Vec<i16> = records
        .iter()
        .map(|r| i16::from(r.humidity_percent))
        .collect();
    let co2_ppms: Vec<Option<i16>> = records
        .iter()
        .map(|r| r.co2_ppm.map(|v| v as i16))
        .collect();

    let mut tx = pool.begin().await?;

    sqlx::query!(
        r#"
        INSERT INTO switchbot_measurements (device_id, measured_at, temperature_celsius, humidity_percent, co2_ppm)
        SELECT * FROM UNNEST($1::BYTEA[], $2::TIMESTAMPTZ[], $3::FLOAT4[], $4::INT2[], $5::INT2[])
        ON CONFLICT (device_id, measured_at) DO NOTHING
        "#,
        &device_ids as &[&[u8]],
        &measured_ats,
        &temperature_celsiuses,
        &humidity_percents,
        &co2_ppms as &[Option<i16>],
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(())
}
