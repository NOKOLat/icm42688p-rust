# icm42688p-rust

[日本語](README.ja.md)

Rust driver for the TDK InvenSense ICM-42688-P 6-axis IMU.

This crate keeps the transport layer small and explicit through `RegisterBus`, so the same driver can be used with Linux I2C, embedded-hal based buses, test doubles, or another register access implementation.

## Status

This is an early driver. The current API supports:

- connection check with `WHO_AM_I`
- accelerometer configuration
- gyroscope configuration
- raw accelerometer and gyroscope reads
- converted acceleration in `m/s^2` and angular velocity in `dps`
- simple static calibration offsets

## Crate Layout

```text
src/
|-- lib.rs
|-- icm42688p.rs
|-- icm42688p_defs.rs
`-- register_bus.rs

examples/
`-- linux_i2c.rs
```

`src/register_bus.rs` defines the minimal register read/write trait used by the driver. Platform-specific bus code is intentionally kept out of the driver and shown in `examples/`.

## Usage

Implement `RegisterBus` for your bus type, then pass it to `Icm42688p::new`.

```rust
use icm42688p_rust::{accel, gyro, Icm42688p, RegisterBus};

struct MyBus;

impl RegisterBus for MyBus {
    type Error = ();

    fn write_reg(&mut self, reg: u8, value: u8) -> Result<(), Self::Error> {
        // Write `value` to `reg` using I2C, SPI, or another transport.
        Ok(())
    }

    fn read_reg<const N: usize>(&mut self, reg: u8) -> Result<[u8; N], Self::Error> {
        // Read `N` bytes starting at `reg`.
        Ok([0; N])
    }
}

fn main() -> Result<(), ()> {
    let bus = MyBus;
    let mut imu = Icm42688p::new(bus);

    imu.accel_config(
        accel::Mode::LowNoise,
        accel::Scale::Scale16g,
        accel::Odr::Odr00100hz,
        accel::Dlpf::Odr02,
    )?;

    imu.gyro_config(
        gyro::Mode::LowNoise,
        gyro::Scale::Dps2000,
        gyro::Odr::Odr00100hz,
        gyro::Dlpf::Odr02,
    )?;

    imu.calibration(100)?;

    let (accel_raw, gyro_raw) = imu.get_motion_raw()?;
    let (accel_ms2, gyro_dps) = imu.get_motion()?;

    Ok(())
}
```

## Linux I2C Example

`examples/linux_i2c.rs` shows a Raspberry Pi style Linux I2C setup using `linux-embedded-hal`.

Build the example:

```sh
cargo build --example linux_i2c
```

Run it on a machine with the sensor connected:

```sh
cargo run --example linux_i2c
```

The example currently uses:

- I2C bus: `/dev/i2c-1`
- device address: `0x69`
- accelerometer ODR: `100 Hz`
- gyroscope ODR: `100 Hz`

Adjust those constants in `examples/linux_i2c.rs` for your board.

## Notes

- `get_motion_raw()` returns `[i16; 3]` raw accelerometer and gyroscope values.
- `get_motion()` returns converted values as `[f32; 3]`: acceleration in `m/s^2`, gyro in `dps`.
- After changing sensor mode/configuration, wait briefly before reading samples. The Linux example waits `100 ms` after configuration, then calibrates with 100 samples. Calibration waits `10 ms` between samples internally.
