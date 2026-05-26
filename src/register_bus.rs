pub trait RegisterBus {
    type Error;

    fn write_reg(&mut self, reg: u8, value: u8) -> Result<(), Self::Error>;

    fn read_reg<const N: usize>(&mut self, reg: u8) -> Result<[u8; N], Self::Error>;
}
