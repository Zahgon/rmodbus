pub mod context;
pub mod representable;
pub mod storage;

use core::slice;
pub use representable::representations;

#[allow(clippy::wildcard_imports)]
use crate::consts::*;
use crate::{calc_crc16, calc_lrc, ErrorKind, ModbusProto, VectorTrait};

macro_rules! tcp_response_set_data_len {
    ($self: expr, $len:expr) => {
        if $self.proto == ModbusProto::TcpUdp {
            $self.response.extend(&($len as u16).to_be_bytes())?;
        }
    };
}

#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ModbusFrame<'a, V: VectorTrait<u8>> {
    pub unit_id: u8,
    buf: &'a [u8],
    pub response: &'a mut V,
    pub proto: ModbusProto,
    
    pub processing_required: bool,
    
    pub response_required: bool,
    
    pub responding_to_fn: u8,
    
    pub readonly: bool,
    
    pub frame_start: usize,
    
    pub func: ModbusFunction,
    
    pub reg: u16,
    
    pub count: u16,
    
    pub error: Option<ModbusErrorCode>,
}

impl<'a, V: VectorTrait<u8>> ModbusFrame<'a, V> {
    pub fn new(unit_id: u8, buf: &'a [u8], proto: ModbusProto, response: &'a mut V) -> Self { panic!("STUB: not implemented") }
    
    pub fn finalize_response(&mut self) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    
    pub fn process_write<C: context::ModbusContext>(
        &mut self,
        ctx: &mut C,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    
    pub fn get_external_write(&mut self) -> Result<Write<'_>, ErrorKind> { panic!("STUB: not implemented") }
    
    pub fn process_external_write(
        &mut self,
        write_result: Result<(), ErrorKind>,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    #[allow(clippy::manual_is_multiple_of)]
    pub fn process_read<C: context::ModbusContext>(&mut self, ctx: &C) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    #[allow(clippy::manual_is_multiple_of)]
    pub fn get_external_read(&mut self) -> Result<Read<'_>, ErrorKind> { panic!("STUB: not implemented") }

    pub fn process_external_read(
        &mut self,
        read_result: Result<(), ErrorKind>,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    #[allow(clippy::too_many_lines)]
    pub fn parse(&mut self) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn changes(&self) -> Option<Changes> { panic!("STUB: not implemented") }

    pub fn set_modbus_error_if_unset(&mut self, err: &ErrorKind) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Changes {
    Coils { reg: u16, count: u16 },
    Holdings { reg: u16, count: u16 },
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct WriteBits<'a> {
    pub address: u16,
    pub count: u16,
    pub data: &'a [u8],
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct WriteWords<'a> {
    pub address: u16,
    pub count: u16,
    pub data: &'a [u8],
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Write<'a> {
    Bits(WriteBits<'a>),
    Words(WriteWords<'a>),
}

#[derive(Debug, Eq, PartialEq)]
pub struct ReadBits<'a> {
    pub address: u16,
    pub count: u16,
    pub buf: &'a mut [u8],
}

#[derive(Debug, Eq, PartialEq)]
pub struct ReadWords<'a> {
    pub address: u16,
    pub count: u16,
    pub buf: &'a mut [u8],
}

#[derive(Debug, Eq, PartialEq)]
pub enum Read<'a> {
    Bits(ReadBits<'a>),
    Words(ReadWords<'a>),
}
