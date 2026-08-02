use crate::{
    calc_crc16, calc_lrc, consts::ModbusFunction, ErrorKind, ModbusFrameBuf, ModbusProto,
    VectorTrait,
};

#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ModbusRequest {
    
    pub tr_id: u16,
    pub unit_id: u8,
    pub func: ModbusFunction,
    pub reg: u16,
    pub count: u16,
    pub proto: ModbusProto,
}

macro_rules! parse_reg {
    ($self: expr, $buf: expr, $result: expr, $t: ty) => {{
        
        let data = $self.parse_slice($buf)?;
        let mut pos = 0;
        while pos < data.len() - 1 {
            let value = <$t>::from_be_bytes([data[pos], data[pos + 1]]);
            if $result.len() >= usize::from($self.count) {
                break;
            }
            $result.push(value)?;
            pos += 2;
        }
    }};
}

macro_rules! parse_reg32_be {
    ($self: expr, $buf: expr, $result: expr, $t: ty) => {{
        
        let data = $self.parse_slice($buf)?;
        let mut pos = 0;
        while pos < data.len() - 3 {
            let value =
                <$t>::from_be_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
            if $result.len() >= usize::from($self.count) {
                break;
            }
            $result.push(value)?;
            pos += 4;
        }
    }};
}

macro_rules! parse_reg32_le {
    ($self: expr, $buf: expr, $result: expr, $t: ty) => {{
        
        let data = $self.parse_slice($buf)?;
        let mut pos = 0;
        while pos < data.len() - 3 {
            let value =
                <$t>::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
            if $result.len() >= usize::from($self.count) {
                break;
            }
            $result.push(value)?;
            pos += 4;
        }
    }};
}

impl ModbusRequest {
    
    pub fn new(unit_id: u8, proto: ModbusProto) -> Self { panic!("STUB: not implemented") }

    pub fn new_tcp_udp(unit_id: u8, tr_id: u16) -> Self { panic!("STUB: not implemented") }

    pub fn generate_get_coils<V: VectorTrait<u8>>(
        &mut self,
        reg: u16,
        count: u16,
        request: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn generate_get_discretes<V: VectorTrait<u8>>(
        &mut self,
        reg: u16,
        count: u16,
        request: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn generate_get_holdings<V: VectorTrait<u8>>(
        &mut self,
        reg: u16,
        count: u16,
        request: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn generate_get_inputs<V: VectorTrait<u8>>(
        &mut self,
        reg: u16,
        count: u16,
        request: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn generate_set_coil<V: VectorTrait<u8>, S: Into<u8>>(
        &mut self,
        reg: u16,
        value: S,
        request: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn generate_set_holding<V: VectorTrait<u8>>(
        &mut self,
        reg: u16,
        value: u16,
        request: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    #[allow(clippy::cast_possible_truncation)]
    pub fn generate_set_holdings_bulk<V: VectorTrait<u8>>(
        &mut self,
        reg: u16,
        values: &[u16],
        request: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn generate_set_holdings_bulk_from_slice<V: VectorTrait<u8>>(
        &mut self,
        reg: u16,
        values: &[u8],
        request: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    #[allow(clippy::cast_possible_truncation)]
    pub fn generate_set_holdings_string<V: VectorTrait<u8>>(
        &mut self,
        reg: u16,
        values: &str,
        request: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    #[allow(clippy::cast_possible_truncation)]
    pub fn generate_set_coils_bulk<V: VectorTrait<u8>, S: Into<u8> + Copy>(
        &mut self,
        reg: u16,
        values: &[S],
        request: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    fn parse_response(&self, buf: &[u8]) -> Result<(usize, usize), ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_ok(&self, buf: &[u8]) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_u16<V: VectorTrait<u16>>(
        &self,
        buf: &[u8],
        result: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_i16<V: VectorTrait<i16>>(
        &self,
        buf: &[u8],
        result: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_u32_be<V: VectorTrait<u32>>(
        &self,
        buf: &[u8],
        result: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_i32_be<V: VectorTrait<i32>>(
        &self,
        buf: &[u8],
        result: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_f32_be<V: VectorTrait<f32>>(
        &self,
        buf: &[u8],
        result: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_u32_le<V: VectorTrait<u32>>(
        &self,
        buf: &[u8],
        result: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_i32_le<V: VectorTrait<i32>>(
        &self,
        buf: &[u8],
        result: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_f32_le<V: VectorTrait<f32>>(
        &self,
        buf: &[u8],
        result: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    #[cfg(feature = "std")]
    pub fn parse_string(&self, buf: &[u8], result: &mut String) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    #[cfg(feature = "std")]
    pub fn parse_string_utf8(&self, buf: &[u8]) -> Result<String, ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_slice<'a>(&'a self, buf: &'a [u8]) -> Result<&'a [u8], ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_bool<V: VectorTrait<bool>>(
        &self,
        buf: &[u8],
        result: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    pub fn parse_bool_u8<V: VectorTrait<u8>>(
        &self,
        buf: &[u8],
        result: &mut V,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    fn generate<V: VectorTrait<u8>>(&self, data: &[u8], request: &mut V) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
}

#[cfg(test)]
#[cfg(feature = "std")]
mod tests {
    use super::*;

    struct ExpectedParseResults<'a> {
        parse_slice: &'a [u8],
        parse_u16: &'a [u16],
        parse_i16: &'a [i16],
        parse_bool: &'a [bool],
        
        parse_string: &'a str,
        
        parse_string_utf8: Result<&'a str, ErrorKind>,
    }

    struct ExpectedSet<'a> {
        gen: &'a [u8],
        full_response: &'a [u8],
        parsed: Option<ExpectedParseResults<'a>>,
    }

    fn test_func(
        u_id: u8,
        proto: ModbusProto,
        gen_func: fn(&mut ModbusRequest, &mut Vec<u8>) -> Result<(), ErrorKind>,
        exp: ExpectedSet,
    ) {
        let mut req = ModbusRequest::new(u_id, proto);
        let mut msg = Vec::new();
        gen_func(&mut req, &mut msg).unwrap();
        assert_eq!(
            msg, exp.gen,
            "Generated message mismatch: {:02X?} != {:02X?}",
            msg, exp.gen
        );
        req.parse_response(exp.full_response).unwrap();
        req.parse_ok(exp.full_response).unwrap();

        if let Some(p) = exp.parsed {
            let b = req.parse_slice(exp.full_response).unwrap();
            assert_eq!(
                b, p.parse_slice,
                "parse_slice data mismatch: {:02X?} != {:02X?}",
                b, p.parse_slice
            );

            let mut b = Vec::new();
            req.parse_u16(exp.full_response, &mut b).unwrap();
            assert_eq!(
                b, p.parse_u16,
                "parse_u16 data mismatch: {:02X?} != {:02X?}",
                b, p.parse_u16
            );

            let mut b = Vec::new();
            req.parse_i16(exp.full_response, &mut b).unwrap();
            assert_eq!(
                b, p.parse_i16,
                "parse_i16 data mismatch: {:02X?} != {:02X?}",
                b, p.parse_i16
            );

            let mut b = Vec::new();
            req.parse_bool(exp.full_response, &mut b).unwrap();
            assert_eq!(
                b, p.parse_bool,
                "parse_bool data mismatch: {:?} != {:?}",
                b, p.parse_bool
            );

            let mut s = String::new();
            req.parse_string(exp.full_response, &mut s).unwrap();
            assert_eq!(s, p.parse_string, "parse_string data mismatch");

            let s = req.parse_string_utf8(exp.full_response);
            assert_eq!(
                s,
                p.parse_string_utf8.map(ToString::to_string),
                "parse_string_utf8 data mismatch"
            );
        }
    }

    #[test]
    fn test_rtu_gen_get_coils() {
        test_func(
            0x04,
            ModbusProto::Rtu,
            |req, msg| req.generate_get_coils(0x000A, 0x000D, msg),
            ExpectedSet {
                gen: &[0x04, 0x01, 0x00, 0x0A, 0x00, 0x0D, 0xDD, 0x98],
                full_response: &[0x04, 0x01, 0x02, 0x0A, 0x11, 0xB3, 0x50],
                parsed: Some(ExpectedParseResults {
                    parse_slice: &[0x0A, 0x11],
                    parse_u16: &[0x0A11_u16],
                    parse_i16: &[0x0A11_i16],
                    parse_bool: &[
                        false, true, false, true, false, false, false, false, true, false, false,
                        false, true,
                    ],
                    parse_string: std::str::from_utf8(&[0x0A, 0x11]).unwrap(),
                    parse_string_utf8: Ok(std::str::from_utf8(&[0x0A, 0x11]).unwrap()),
                }),
            },
        );
    }

    #[test]
    fn test_rtu_gen_get_discretes() {
        test_func(
            0x04,
            ModbusProto::Rtu,
            |req, msg| req.generate_get_discretes(0x000A, 0x000D, msg),
            ExpectedSet {
                gen: &[0x04, 0x02, 0x00, 0x0A, 0x00, 0x0D, 0x99, 0x98],
                full_response: &[0x04, 0x02, 0x02, 0x0A, 0x11, 0xB3, 0x14],
                parsed: Some(ExpectedParseResults {
                    parse_slice: &[0x0A, 0x11],
                    parse_u16: &[0x0A11_u16],
                    parse_i16: &[0x0A11_i16],
                    parse_bool: &[
                        false, true, false, true, false, false, false, false, true, false, false,
                        false, true,
                    ],
                    parse_string: std::str::from_utf8(&[0x0A, 0x11]).unwrap(),
                    parse_string_utf8: Ok(std::str::from_utf8(&[0x0A, 0x11]).unwrap()),
                }),
            },
        );
    }

    #[test]
    fn test_rtu_gen_get_holdings() {
        test_func(
            0x01,
            ModbusProto::Rtu,
            |req, msg| req.generate_get_holdings(0x0000, 0x0002, msg),
            ExpectedSet {
                gen: &[0x01, 0x03, 0x00, 0x00, 0x00, 0x02, 0xC4, 0x0B],
                full_response: &[0x01, 0x03, 0x04, 0x00, 0x06, 0x00, 0x05, 0xDA, 0x31],
                parsed: Some(ExpectedParseResults {
                    parse_slice: &[0x00, 0x06, 0x00, 0x05],
                    parse_u16: &[0x0006_u16, 0x0005_u16],
                    parse_i16: &[0x0006_i16, 0x0005_i16],
                    parse_bool: &[false, false],
                    
                    parse_string: std::str::from_utf8(&[]).unwrap(),
                    parse_string_utf8: Ok(std::str::from_utf8(&[0x00, 0x06, 0x00, 0x05]).unwrap()),
                }),
            },
        );
    }

    #[test]
    fn test_rtu_gen_get_inputs() {
        test_func(
            0x01,
            ModbusProto::Rtu,
            |req, msg| req.generate_get_inputs(0x0000, 0x0002, msg),
            ExpectedSet {
                gen: &[0x01, 0x04, 0x00, 0x00, 0x00, 0x02, 0x71, 0xCB],
                full_response: &[0x01, 0x04, 0x04, 0x00, 0x06, 0x00, 0x05, 0xDB, 0x86],
                parsed: Some(ExpectedParseResults {
                    parse_slice: &[0x00, 0x06, 0x00, 0x05],
                    parse_u16: &[0x0006_u16, 0x0005_u16],
                    parse_i16: &[0x0006_i16, 0x0005_i16],
                    parse_bool: &[false, false],
                    
                    parse_string: std::str::from_utf8(&[]).unwrap(),
                    parse_string_utf8: Ok(std::str::from_utf8(&[0x00, 0x06, 0x00, 0x05]).unwrap()),
                }),
            },
        );
    }

    #[test]
    fn test_rtu_set_coil() {
        test_func(
            0x11,
            ModbusProto::Rtu,
            |req, msg| req.generate_set_coil(0x00AC, true, msg),
            ExpectedSet {
                gen: &[0x11, 0x05, 0x00, 0xAC, 0xFF, 0x00, 0x4E, 0x8B],
                
                full_response: &[0x11, 0x05, 0x00, 0xAC, 0xFF, 0x00, 0x4E, 0x8B],
                parsed: None,
            },
        );
    }

    #[test]
    fn test_rtu_set_holding() {
        test_func(
            0x11,
            ModbusProto::Rtu,
            |req, msg| req.generate_set_holding(0x0001, 0x0003, msg),
            ExpectedSet {
                gen: &[0x11, 0x06, 0x00, 0x01, 0x00, 0x03, 0x9A, 0x9B],
                
                full_response: &[0x11, 0x06, 0x00, 0x01, 0x00, 0x03, 0x9A, 0x9B],
                parsed: None,
            },
        );
    }

    #[test]
    fn test_rtu_set_coils_bulk() {
        test_func(
            0x11,
            ModbusProto::Rtu,
            |req, msg| {
                req.generate_set_coils_bulk(
                    0x0013,
                    &[1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1],
                    msg,
                )
            },
            ExpectedSet {
                
                gen: &[
                    0x11, 0x0F, 0x00, 0x13, 0x00, 0x10, 0x02, 0xB3, 0x80, 0x59, 0xD3,
                ],
                
                full_response: &[
                    0x11, 0x0F, 0x00, 0x13, 0x00, 0x10, 0x02, 0xB3, 0x80, 0x59, 0xD3,
                ],
                parsed: None,
            },
        );
    }

    #[test]
    fn test_rtu_set_holdings_bulk() {
        test_func(
            0x11,
            ModbusProto::Rtu,
            |req, msg| req.generate_set_holdings_bulk(0x0001, &[0x000A, 0x0102], msg),
            ExpectedSet {
                gen: &[
                    0x11, 0x10, 0x00, 0x01, 0x00, 0x02, 0x04, 0x00, 0x0A, 0x01, 0x02, 0xC6, 0xF0,
                ],
                
                full_response: &[
                    0x11, 0x10, 0x00, 0x01, 0x00, 0x02, 0x04, 0x00, 0x0A, 0x01, 0x02, 0xC6, 0xF0,
                ],
                parsed: None,
            },
        );
    }

    #[test]
    fn test_rtu_set_holdings_bulk_from_slice() {
        test_func(
            0x11,
            ModbusProto::Rtu,
            |req, msg| {
                req.generate_set_holdings_bulk_from_slice(0x0001, &[0x00, 0x0A, 0x01, 0x02], msg)
            },
            ExpectedSet {
                gen: &[
                    0x11, 0x10, 0x00, 0x01, 0x00, 0x02, 0x04, 0x00, 0x0A, 0x01, 0x02, 0xC6, 0xF0,
                ],
                
                full_response: &[0x11, 0x10, 0x00, 0x01, 0x00, 0x02, 0x12, 0x98],
                parsed: None,
            },
        );
    }

    #[test]
    fn test_rtu_set_holdings_bulk_from_slice_odd() {
        test_func(
            0x11,
            ModbusProto::Rtu,
            |req, msg| {
                req.generate_set_holdings_bulk_from_slice(
                    0x0001,
                    &[0x00, 0x0A, 0x01, 0x02, 0x03],
                    msg,
                )
            },
            ExpectedSet {
                gen: &[
                    0x11, 0x10, 0x00, 0x01, 0x00, 0x03, 0x06, 0x00, 0x0A, 0x01, 0x02, 0x00, 0x03,
                    0xF1, 0xE9,
                ],
                full_response: &[0x11, 0x10, 0x00, 0x01, 0x00, 0x02, 0x06, 0x98, 0x0F],
                parsed: None,
            },
        );
    }
}
