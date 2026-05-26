use embedded_hal::i2c::I2c;
use icm42688p_rust::{Icm42688p, RegisterBus, accel, gyro};
use linux_embedded_hal::{I2CError, I2cdev};
use std::{thread::sleep, time::Duration};

const I2C_BUS_PATH: &str = "/dev/i2c-1";
const DEVICE_ADDR: u8 = 0x69;
const SENSOR_SETTLE_DELAY: Duration = Duration::from_millis(100);
const SAMPLE_INTERVAL: Duration = Duration::from_millis(20);
const CALIBRATION_SAMPLES: usize = 100;

struct LinuxI2cBus {
    i2c: I2cdev,
    address: u8,
}

impl LinuxI2cBus {
    fn new(i2c: I2cdev, address: u8) -> Self {
        Self { i2c, address }
    }
}

impl RegisterBus for LinuxI2cBus {
    type Error = I2CError;

    fn write_reg(&mut self, reg: u8, value: u8) -> Result<(), Self::Error> {
        self.i2c.write(self.address, &[reg, value])
    }

    fn read_reg<const N: usize>(&mut self, reg: u8) -> Result<[u8; N], Self::Error> {
        let mut value = [0u8; N];

        self.i2c.write_read(self.address, &[reg], &mut value)?;

        Ok(value)
    }
}

fn main() -> Result<(), I2CError> {
    let i2c = I2cdev::new(I2C_BUS_PATH)?;
    let bus = LinuxI2cBus::new(i2c, DEVICE_ADDR);
    let mut imu = Icm42688p::new(bus);

    let connected = imu.is_connected()?;
    println!("is_connected = {connected}");

    if !connected {
        println!("ICM42688P was not detected");
        return Ok(());
    }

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

    sleep(SENSOR_SETTLE_DELAY);

    imu.calibration(CALIBRATION_SAMPLES)?;

    for _ in 0..100 {
        let (accel_raw, gyro_raw) = imu.get_motion_raw()?;
        let (accel, gyro) = imu.get_motion()?;

        println!("raw accel = {:?}, raw gyro = {:?}", accel_raw, gyro_raw);
        println!(
            "accel = x:{:.3} y:{:.3} z:{:.3} m/s^2",
            accel[0], accel[1], accel[2]
        );
        println!(
            "gyro = x:{:.3} y:{:.3} z:{:.3} dps",
            gyro[0], gyro[1], gyro[2]
        );

        sleep(SAMPLE_INTERVAL);
    }

    Ok(())
}
