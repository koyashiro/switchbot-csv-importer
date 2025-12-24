use std::fs::File;
use std::io::{BufRead, BufReader, Seek};

use anyhow::bail;
use chrono::{DateTime, LocalResult, NaiveDateTime};
use chrono_tz::Tz;

const MEASURED_AT_INDEX: usize = 0;
const TEMPERATURE_CELSIUS_INDEX: usize = 1;
const HUMIDITY_PERCENT_INDEX: usize = 2;
const CO2_PPM_INDEX: usize = 3;

#[derive(Debug)]
pub struct Record {
    pub measured_at: DateTime<Tz>,
    pub temperature_celsius: f32,
    pub humidity_percent: u8,
    pub co2_ppm: Option<u16>,
}

#[derive(Debug, Clone, Copy)]
enum CsvFormat {
    TemperatureHumidity,
    TemperatureHumidityCo2,
}

#[derive(Debug)]
pub struct CsvRecordIter {
    reader: csv::Reader<File>,
    format: CsvFormat,
    timezone: Tz,
}

impl CsvRecordIter {
    pub fn new(mut file: File, timezone: Tz) -> anyhow::Result<Self> {
        let mut buf_reader = BufReader::new(&file);
        let mut header = String::new();
        buf_reader.read_line(&mut header)?;

        let format = detect_format(&header);

        file.seek(std::io::SeekFrom::Start(0))?;
        let reader = csv::Reader::from_reader(file);

        Ok(Self {
            reader,
            format,
            timezone,
        })
    }
}

impl Iterator for CsvRecordIter {
    type Item = anyhow::Result<Record>;

    fn next(&mut self) -> Option<Self::Item> {
        let row = match self.reader.records().next()? {
            Ok(row) => row,
            Err(e) => return Some(Err(e.into())),
        };

        let record = (|| -> anyhow::Result<Record> {
            let naive = NaiveDateTime::parse_from_str(&row[MEASURED_AT_INDEX], "%Y-%m-%d %H:%M")?;
            let measured_at = match naive.and_local_timezone(self.timezone) {
                LocalResult::Single(dt) => dt,
                LocalResult::Ambiguous(dt, _) => dt,
                LocalResult::None => bail!("invalid timestamp: {}", &row[MEASURED_AT_INDEX]),
            };

            let temperature_celsius = row[TEMPERATURE_CELSIUS_INDEX].parse()?;
            let humidity_percent = row[HUMIDITY_PERCENT_INDEX].parse()?;

            let co2_ppm = match self.format {
                CsvFormat::TemperatureHumidity => Some(row[CO2_PPM_INDEX].parse()?),
                CsvFormat::TemperatureHumidityCo2 => None,
            };

            Ok(Record {
                measured_at,
                temperature_celsius,
                humidity_percent,
                co2_ppm,
            })
        })();

        Some(record)
    }
}

fn detect_format(header: &str) -> CsvFormat {
    if header.contains("Co2") {
        CsvFormat::TemperatureHumidity
    } else {
        CsvFormat::TemperatureHumidityCo2
    }
}
