mod args;
mod csv;
mod db;

use std::fs::File;

use clap::Parser;
use sqlx::postgres::PgPoolOptions;

use crate::args::Args;
use crate::csv::CsvRecordIter;

const BULK_INSERT_SIZE: usize = 1000;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let file = File::open(&args.file)?;
    let iter = CsvRecordIter::new(file, args.timezone)?;

    let pool = PgPoolOptions::new().connect(&args.database_url).await?;

    let mut buffer = Vec::with_capacity(BULK_INSERT_SIZE);
    let mut total = 0;

    for result in iter {
        let record = result?;
        buffer.push(record);

        if buffer.len() >= BULK_INSERT_SIZE {
            db::bulk_insert_measurements(&pool, args.device_id.as_bytes(), &buffer).await?;
            total += buffer.len();
            buffer.clear();
        }
    }

    if !buffer.is_empty() {
        db::bulk_insert_measurements(&pool, args.device_id.as_bytes(), &buffer).await?;
        total += buffer.len();
    }

    println!("Inserted {} records from {:?}", total, args.file);

    Ok(())
}
