CREATE TYPE switchbot_device_type AS ENUM (
  'hub',
  'hub_plus',
  'hub_mini',
  'hub_2',
  'hub_3',
  'meter',
  'meter_plus',
  'wo_io_sensor',
  'meter_pro',
  'meter_pro_co2'
);

CREATE TABLE switchbot_devices (
  id BYTES PRIMARY KEY,
  type switchbot_device_type NOT NULL,
  name STRING NOT NULL,
  sort_order INT NOT NULL,
  CONSTRAINT chk_switchbot_devices_id CHECK (length (id) = 6)
);

CREATE INDEX idx_switchbot_devices_sort_order ON switchbot_devices (sort_order);

CREATE TABLE switchbot_measurements (
  device_id BYTES NOT NULL,
  measured_at TIMESTAMPTZ NOT NULL,
  temperature_celsius FLOAT,
  humidity_percent INT,
  co2_ppm INT,
  PRIMARY KEY (device_id, measured_at),
  CONSTRAINT fk_switchbot_measurements_device_id FOREIGN KEY (device_id) REFERENCES switchbot_devices (id)
);
