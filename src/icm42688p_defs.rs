pub mod reg {
    pub const WHO_AM_I_VALUE: u8 = 0x47;

    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Bank0 {
        AccelDataX1 = 0x1F,
        GyroDataX1 = 0x25,
        PwrMgmt0 = 0x4E,
        GyroConfig0 = 0x4F,
        AccelConfig0 = 0x50,
        GyroConfig1 = 0x51,
        GyroAccelConfig0 = 0x52,
        WhoAmI = 0x75,
    }
}

pub mod gyro {
    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Mode {
        Off = 0x00,
        Standby = 0x01,
        LowNoise = 0x03,
    }

    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Scale {
        Dps2000 = 0x00,
        Dps1000 = 0x01,
        Dps0500 = 0x02,
        Dps0250 = 0x03,
        Dps0125 = 0x04,
        Dps0062 = 0x05,
        Dps0031 = 0x06,
        Dps0015 = 0x07,
    }

    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Odr {
        Odr32000hz = 0x01,
        Odr16000hz = 0x02,
        Odr08000hz = 0x03,
        Odr04000hz = 0x04,
        Odr02000hz = 0x05,
        Odr01000hz = 0x06,
        Odr00200hz = 0x07,
        Odr00100hz = 0x08,
        Odr00050hz = 0x09,
        Odr00025hz = 0x0A,
        Odr00012hz = 0x0B,
        Odr00500hz = 0x0F,
    }

    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Dlpf {
        Odr02 = 0x00,
        Odr04 = 0x01,
        Odr05 = 0x02,
        Odr08 = 0x03,
        Odr10 = 0x04,
        Odr16 = 0x05,
        Odr20 = 0x06,
        Odr40 = 0x07,
    }
}

pub mod accel {
    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Mode {
        Off = 0x00,
        LowPower = 0x02,
        LowNoise = 0x03,
    }

    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Scale {
        Scale16g = 0x00,
        Scale08g = 0x01,
        Scale04g = 0x02,
        Scale02g = 0x03,
    }

    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Odr {
        Odr32000hz = 0x01,
        Odr16000hz = 0x02,
        Odr08000hz = 0x03,
        Odr04000hz = 0x04,
        Odr02000hz = 0x05,
        Odr01000hz = 0x06,
        Odr00200hz = 0x07,
        Odr00100hz = 0x08,
        Odr00050hz = 0x09,
        Odr00025hz = 0x0A,
        Odr00012hz = 0x0B,
        Odr00006hz = 0x0C,
        Odr00003hz = 0x0D,
        Odr00001hz = 0x0E,
        Odr00500hz = 0x0F,
    }

    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Dlpf {
        Odr02 = 0x00,
        Odr04 = 0x01,
        Odr05 = 0x02,
        Odr08 = 0x03,
        Odr10 = 0x04,
        Odr16 = 0x05,
        Odr20 = 0x06,
        Odr40 = 0x07,
    }
}
