
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ModbusFunction {
    
    GetCoils = 0x01,
    
    GetDiscretes = 0x02,
    
    GetHoldings = 0x03,
    
    GetInputs = 0x04,
    
    SetCoil = 0x05,
    
    SetHolding = 0x06,
    
    SetCoilsBulk = 0x0F,
    
    SetHoldingsBulk = 0x10,
}

impl TryFrom<u8> for ModbusFunction {
    type Error = crate::ErrorKind;
    fn try_from(value: u8) -> Result<Self, Self::Error> { panic!("STUB: not implemented") }
}

impl ModbusFunction {
    
    pub fn byte(&self) -> u8 { panic!("STUB: not implemented") }

    pub fn is_read(&self) -> bool { panic!("STUB: not implemented") }

    pub fn is_write(&self) -> bool { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum ModbusErrorCode {
    NoError = 0x00,
    IllegalFunction = 0x01,
    IllegalDataAddress = 0x02,
    IllegalDataValue = 0x03,
    SlaveDeviceFailure = 0x04,
    Acknowledge = 0x05,
    SlaveDeviceBusy = 0x06,
    NegativeAcknowledge = 0x07,
    MemoryParityError = 0x08,
    GatewayPathUnavailable = 0x09,
    GatewayTargetFailed = 0x0A,
    InvalidCrc = 0x15,
}

impl TryFrom<u8> for ModbusErrorCode {
    type Error = crate::ErrorKind;
    fn try_from(value: u8) -> Result<Self, Self::Error> { panic!("STUB: not implemented") }
}

impl ModbusErrorCode {
    
    pub fn byte(&self) -> u8 { panic!("STUB: not implemented") }
}
