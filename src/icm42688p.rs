use crate::icm42688p_defs::{
    accel, gyro,
    reg::{self, WHO_AM_I_VALUE},
};
use crate::register_bus::RegisterBus;
use std::{thread::sleep, time::Duration};

const GRAVITY_MS2: f32 = 9.8;

pub struct Icm42688p<BUS> {
    bus: BUS,
    accel_mode_tmp: u8,
    gyro_mode_tmp: u8,
    accel_dlpf_tmp: u8,
    gyro_dlpf_tmp: u8,
    accel_scale_value: f32,
    gyro_scale_value: f32,
    accel_offset: [i16; 3],
    gyro_offset: [i16; 3],
}

impl<BUS> Icm42688p<BUS>
where
    BUS: RegisterBus,
{
    pub fn new(bus: BUS) -> Self {
        Self {
            bus,
            accel_mode_tmp: accel::Mode::Off as u8,
            gyro_mode_tmp: gyro::Mode::Off as u8,
            accel_dlpf_tmp: accel::Dlpf::Odr02 as u8,
            gyro_dlpf_tmp: gyro::Dlpf::Odr02 as u8,
            accel_scale_value: 16.0 / 32768.0 * GRAVITY_MS2,
            gyro_scale_value: 2000.0 / 32768.0,
            accel_offset: [0; 3],
            gyro_offset: [0; 3],
        }
    }

    // 接続チェック
    pub fn is_connected(&mut self) -> Result<bool, BUS::Error> {
        self.bus
            .read_reg::<1>(reg::Bank0::WhoAmI as u8)
            .map(|who_am_i| who_am_i[0] == WHO_AM_I_VALUE)
    }

    // 加速度の設定
    pub fn accel_config(
        &mut self,
        accel_mode: accel::Mode,
        accel_scale: accel::Scale,
        accel_odr: accel::Odr,
        accel_dlpf: accel::Dlpf,
    ) -> Result<(), BUS::Error> {
        self.accel_mode_tmp = accel_mode as u8;

        let command = (self.gyro_mode_tmp << 2) | self.accel_mode_tmp;
        self.bus.write_reg(reg::Bank0::PwrMgmt0 as u8, command)?;

        let command = ((accel_scale as u8) << 5) | (accel_odr as u8);
        self.bus
            .write_reg(reg::Bank0::AccelConfig0 as u8, command)?;

        self.accel_dlpf_tmp = accel_dlpf as u8;

        let command = self.gyro_dlpf_tmp | (self.accel_dlpf_tmp << 4);
        self.bus
            .write_reg(reg::Bank0::GyroAccelConfig0 as u8, command)?;

        self.accel_scale_value = 16.0 / 2.0_f32.powi(accel_scale as i32) / 32768.0 * GRAVITY_MS2;

        Ok(())
    }

    // 角速度の設定
    pub fn gyro_config(
        &mut self,
        gyro_mode: gyro::Mode,
        gyro_scale: gyro::Scale,
        gyro_odr: gyro::Odr,
        gyro_dlpf: gyro::Dlpf,
    ) -> Result<(), BUS::Error> {
        self.gyro_mode_tmp = gyro_mode as u8;

        let command = (self.gyro_mode_tmp << 2) | self.accel_mode_tmp;
        self.bus.write_reg(reg::Bank0::PwrMgmt0 as u8, command)?;

        let command = ((gyro_scale as u8) << 5) | (gyro_odr as u8);
        self.bus.write_reg(reg::Bank0::GyroConfig0 as u8, command)?;

        self.gyro_dlpf_tmp = gyro_dlpf as u8;

        let command = self.gyro_dlpf_tmp | (self.accel_dlpf_tmp << 4);
        self.bus
            .write_reg(reg::Bank0::GyroAccelConfig0 as u8, command)?;

        self.gyro_scale_value = 2000.0 / 2.0_f32.powi(gyro_scale as i32) / 32768.0;

        Ok(())
    }

    // 静止キャリブレーション
    pub fn calibration(&mut self, samples: usize) -> Result<(), BUS::Error> {
        const CALIBRATION_INTERVAL: Duration = Duration::from_millis(10);

        if samples == 0 {
            return Ok(());
        }

        self.accel_offset = [0; 3];
        self.gyro_offset = [0; 3];

        let mut accel_sum = [0i64; 3];
        let mut gyro_sum = [0i64; 3];

        for sample_index in 0..samples {
            let (accel, gyro) = self.get_motion_raw_unoffset()?;

            for i in 0..3 {
                accel_sum[i] += accel[i] as i64;
                gyro_sum[i] += gyro[i] as i64;
            }

            if sample_index + 1 < samples {
                sleep(CALIBRATION_INTERVAL);
            }
        }

        let samples = samples as f32;
        let accel_target = [0.0, 0.0, GRAVITY_MS2 / self.accel_scale_value];
        let gyro_target = [0.0; 3];

        for i in 0..3 {
            self.accel_offset[i] = (accel_sum[i] as f32 / samples - accel_target[i]).round() as i16;
            self.gyro_offset[i] = (gyro_sum[i] as f32 / samples - gyro_target[i]).round() as i16;
        }

        Ok(())
    }

    // センサー生データ取得
    pub fn get_motion_raw(&mut self) -> Result<([i16; 3], [i16; 3]), BUS::Error> {
        let (mut accel, mut gyro) = self.get_motion_raw_unoffset()?;

        for i in 0..3 {
            accel[i] = accel[i].saturating_sub(self.accel_offset[i]);
            gyro[i] = gyro[i].saturating_sub(self.gyro_offset[i]);
        }

        Ok((accel, gyro))
    }

    // センサー単位換算値取得
    pub fn get_motion(&mut self) -> Result<([f32; 3], [f32; 3]), BUS::Error> {
        let (accel_raw, gyro_raw) = self.get_motion_raw()?;

        let accel = [
            accel_raw[0] as f32 * self.accel_scale_value,
            accel_raw[1] as f32 * self.accel_scale_value,
            accel_raw[2] as f32 * self.accel_scale_value,
        ];
        let gyro = [
            gyro_raw[0] as f32 * self.gyro_scale_value,
            gyro_raw[1] as f32 * self.gyro_scale_value,
            gyro_raw[2] as f32 * self.gyro_scale_value,
        ];

        Ok((accel, gyro))
    }

    // センサーデータ取得
    fn get_motion_raw_unoffset(&mut self) -> Result<([i16; 3], [i16; 3]), BUS::Error> {
        let data = self.bus.read_reg::<12>(reg::Bank0::AccelDataX1 as u8)?;

        let accel = [
            i16::from_be_bytes([data[0], data[1]]),
            i16::from_be_bytes([data[2], data[3]]),
            i16::from_be_bytes([data[4], data[5]]),
        ];
        let gyro = [
            i16::from_be_bytes([data[6], data[7]]),
            i16::from_be_bytes([data[8], data[9]]),
            i16::from_be_bytes([data[10], data[11]]),
        ];

        Ok((accel, gyro))
    }
}
