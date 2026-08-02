
#![cfg_attr(not(feature = "std"), no_std)]

pub mod client;
pub mod consts;
pub mod server;

mod vector;
pub use vector::VectorTrait;

mod error;
pub use error::ErrorKind;

#[cfg(test)]
mod tests;

#[derive(PartialEq, Eq, Debug, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ModbusProto {
    Rtu,
    Ascii,
    TcpUdp,
}

pub type ModbusFrameBuf = [u8; 256];

pub fn parse_ascii_frame(
    data: &[u8],
    data_len: usize,
    frame_buf: &mut [u8],
    frame_pos: u8,
) -> Result<u8, ErrorKind> { panic!("STUB: not implemented") }

pub fn generate_ascii_frame<V: VectorTrait<u8>>(
    data: &[u8],
    result: &mut V,
) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

fn calc_crc16(frame: &[u8], data_length: u8) -> u16 { panic!("STUB: not implemented") }

#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::cast_sign_loss)]
fn calc_lrc(frame: &[u8], data_length: u8) -> u8 { panic!("STUB: not implemented") }

fn chr_to_hex(c: u8) -> Result<u8, ErrorKind> { panic!("STUB: not implemented") }

#[inline]
fn hex_to_chr(h: u8) -> u8 { panic!("STUB: not implemented") }

pub fn guess_response_frame_len(buf: &[u8], proto: ModbusProto) -> Result<u8, ErrorKind> { panic!("STUB: not implemented") }

pub fn guess_request_frame_len(frame: &[u8], proto: ModbusProto) -> Result<u8, ErrorKind> { panic!("STUB: not implemented") }
