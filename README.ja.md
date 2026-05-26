# icm42688p-rust

[English](README.md)

TDK InvenSense ICM-42688-P 6軸IMU用のRustドライバです。

このcrateでは、通信層を `RegisterBus` として小さく明示的に分離しています。そのため、Linux I2C、embedded-halベースのバス、テスト用のモック、その他のレジスタアクセス実装と組み合わせて同じドライバを使えます。

## 状態

このドライバは初期段階です。現在のAPIは以下に対応しています。

- `WHO_AM_I` による接続確認
- 加速度センサーの設定
- ジャイロセンサーの設定
- 加速度とジャイロのraw値読み出し
- 加速度 `m/s^2`、角速度 `dps` への変換
- 静止状態での簡易キャリブレーションオフセット

## crate構成

```text
src/
|-- lib.rs
|-- icm42688p.rs
|-- icm42688p_defs.rs
`-- register_bus.rs

examples/
`-- linux_i2c.rs
```

`src/register_bus.rs` では、ドライバが使う最小限のレジスタ読み書きtraitを定義しています。プラットフォーム固有のバス実装はドライバ本体に含めず、`examples/` にサンプルとして置いています。

## 使い方

使用するバス型に `RegisterBus` を実装し、それを `Icm42688p::new` に渡します。

```rust
use icm42688p_rust::{accel, gyro, Icm42688p, RegisterBus};

struct MyBus;

impl RegisterBus for MyBus {
    type Error = ();

    fn write_reg(&mut self, reg: u8, value: u8) -> Result<(), Self::Error> {
        // I2C、SPI、その他の通信で `reg` に `value` を書き込みます。
        Ok(())
    }

    fn read_reg<const N: usize>(&mut self, reg: u8) -> Result<[u8; N], Self::Error> {
        // `reg` から始まる `N` バイトを読み出します。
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

## Linux I2Cサンプル

`examples/linux_i2c.rs` には、`linux-embedded-hal` を使ったRaspberry Pi風のLinux I2Cサンプルがあります。

サンプルをビルドします。

```sh
cargo build --example linux_i2c
```

センサーを接続した環境で実行します。

```sh
cargo run --example linux_i2c
```

このサンプルでは現在、以下の設定を使っています。

- I2Cバス: `/dev/i2c-1`
- デバイスアドレス: `0x69`
- 加速度センサーODR: `100 Hz`
- ジャイロセンサーODR: `100 Hz`

使用するボードに合わせて、`examples/linux_i2c.rs` 内の定数を変更してください。

## メモ

- `get_motion_raw()` は、加速度とジャイロのraw値を `[i16; 3]` で返します。
- `get_motion()` は、変換済みの値を `[f32; 3]` で返します。加速度は `m/s^2`、ジャイロは `dps` です。
- センサーのモードや設定を変更したあとは、読み出し前に少し待機してください。Linuxサンプルでは設定後に `100 ms` 待機し、その後100サンプルでキャリブレーションします。キャリブレーション中は内部でサンプル間に `10 ms` 待機します。
