use core::num::TryFromIntError;

use crate::consts::ModbusErrorCode;

#[allow(clippy::module_name_repetitions)]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ErrorKind {
    OOB,
    OOBContext,
    FrameBroken,
    FrameCRCError,
    IllegalFunction,
    IllegalDataAddress,
    IllegalDataValue,
    SlaveDeviceFailure,
    Acknowledge,
    SlaveDeviceBusy,
    NegativeAcknowledge,
    MemoryParityError,
    GatewayPathUnavailable,
    GatewayTargetFailed,
    CommunicationError,
    UnknownError,
    Utf8Error,
    ReadCallOnWriteFrame,
    WriteCallOnReadFrame,
}

impl ErrorKind {
    pub fn from_modbus_error(code: u8) -> Self { panic!("STUB: not implemented") }

    pub fn is_modbus_error(&self) -> bool { panic!("STUB: not implemented") }

    pub fn to_modbus_error(&self) -> Result<ModbusErrorCode, ErrorKind> { panic!("STUB: not implemented") }
}

impl core::fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl From<TryFromIntError> for ErrorKind {
    fn from(_: TryFromIntError) -> Self { panic!("STUB: not implemented") }
}

impl core::error::Error for ErrorKind {}
