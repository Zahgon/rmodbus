use crate::{ErrorKind, VectorTrait};

use super::representable::RegisterRepresentable;

#[allow(clippy::module_name_repetitions)]
pub trait ModbusContext {
    
    fn get_inputs_as_u8<V: VectorTrait<u8>>(
        &self,
        reg: u16,
        count: u16,
        result: &mut V,
    ) -> Result<(), ErrorKind>;

    fn get_holdings_as_u8<V: VectorTrait<u8>>(
        &self,
        reg: u16,
        count: u16,
        result: &mut V,
    ) -> Result<(), ErrorKind>;

    fn set_inputs_from_u8(&mut self, reg: u16, values: &[u8]) -> Result<(), ErrorKind>;

    fn set_holdings_from_u8(&mut self, reg: u16, values: &[u8]) -> Result<(), ErrorKind>;

    fn get_coils_as_u8<V: VectorTrait<u8>>(
        &self,
        reg: u16,
        count: u16,
        result: &mut V,
    ) -> Result<(), ErrorKind>;

    fn get_coils_as_u8_bytes<V: VectorTrait<u8>>(
        &self,
        reg: u16,
        count: u16,
        result: &mut V,
    ) -> Result<(), ErrorKind>;

    fn get_discretes_as_u8<V: VectorTrait<u8>>(
        &self,
        reg: u16,
        count: u16,
        result: &mut V,
    ) -> Result<(), ErrorKind>;

    fn get_discretes_as_u8_bytes<V: VectorTrait<u8>>(
        &self,
        reg: u16,
        count: u16,
        result: &mut V,
    ) -> Result<(), ErrorKind>;

    fn set_coils_from_u8(&mut self, reg: u16, count: u16, values: &[u8]) -> Result<(), ErrorKind>;

    fn set_discretes_from_u8(
        &mut self,
        reg: u16,
        count: u16,
        values: &[u8],
    ) -> Result<(), ErrorKind>;

    fn set_coils_from_u8_bytes(&mut self, reg: u16, values: &[u8]) -> Result<(), ErrorKind>;

    fn set_discretes_from_u8_bytes(&mut self, reg: u16, values: &[u8]) -> Result<(), ErrorKind>;

    fn get_coils_bulk<V: VectorTrait<bool>>(
        &self,
        reg: u16,
        count: u16,
        result: &mut V,
    ) -> Result<(), ErrorKind>;

    fn get_discretes_bulk<V: VectorTrait<bool>>(
        &self,
        reg: u16,
        count: u16,
        result: &mut V,
    ) -> Result<(), ErrorKind>;

    fn get_inputs_bulk<V: VectorTrait<u16>>(
        &self,
        reg: u16,
        count: u16,
        result: &mut V,
    ) -> Result<(), ErrorKind>;

    fn get_holdings_bulk<V: VectorTrait<u16>>(
        &self,
        reg: u16,
        count: u16,
        result: &mut V,
    ) -> Result<(), ErrorKind>;

    fn set_coils_bulk(&mut self, reg: u16, values: &[bool]) -> Result<(), ErrorKind>;

    fn set_discretes_bulk(&mut self, reg: u16, values: &[bool]) -> Result<(), ErrorKind>;

    fn set_inputs_bulk(&mut self, reg: u16, values: &[u16]) -> Result<(), ErrorKind>;

    fn set_holdings_bulk(&mut self, reg: u16, values: &[u16]) -> Result<(), ErrorKind>;

    fn get_coil(&self, reg: u16) -> Result<bool, ErrorKind>;

    fn get_discrete(&self, reg: u16) -> Result<bool, ErrorKind>;

    fn get_input(&self, reg: u16) -> Result<u16, ErrorKind>;

    fn get_holding(&self, reg: u16) -> Result<u16, ErrorKind>;

    fn set_coil(&mut self, reg: u16, value: bool) -> Result<(), ErrorKind>;

    fn set_discrete(&mut self, reg: u16, value: bool) -> Result<(), ErrorKind>;

    fn set_input(&mut self, reg: u16, value: u16) -> Result<(), ErrorKind>;

    fn set_holding(&mut self, reg: u16, value: u16) -> Result<(), ErrorKind>;

    fn get_inputs_as_u32(&self, reg: u16) -> Result<u32, ErrorKind>;

    fn get_holdings_as_u32(&self, reg: u16) -> Result<u32, ErrorKind>;

    fn set_inputs_from_u32(&mut self, reg: u16, value: u32) -> Result<(), ErrorKind>;

    fn set_holdings_from_u32(&mut self, reg: u16, value: u32) -> Result<(), ErrorKind>;

    fn get_inputs_as_u64(&self, reg: u16) -> Result<u64, ErrorKind>;

    fn get_holdings_as_u64(&self, reg: u16) -> Result<u64, ErrorKind>;

    fn set_inputs_from_u64(&mut self, reg: u16, value: u64) -> Result<(), ErrorKind>;

    fn set_holdings_from_u64(&mut self, reg: u16, value: u64) -> Result<(), ErrorKind>;

    fn get_inputs_as_f32(&self, reg: u16) -> Result<f32, ErrorKind>;

    fn get_holdings_as_f32(&self, reg: u16) -> Result<f32, ErrorKind>;

    fn set_inputs_from_f32(&mut self, reg: u16, value: f32) -> Result<(), ErrorKind>;

    fn set_holdings_from_f32(&mut self, reg: u16, value: f32) -> Result<(), ErrorKind>;

    #[allow(clippy::cast_possible_truncation)]
    fn get_inputs_as_representable<const N: usize, T: RegisterRepresentable<N>>(
        &self,
        reg: u16,
    ) -> Result<T, ErrorKind> { panic!("STUB: not implemented") }

    #[allow(clippy::cast_possible_truncation)]
    fn get_holdings_as_representable<const N: usize, T: RegisterRepresentable<N>>(
        &self,
        reg: u16,
    ) -> Result<T, ErrorKind> { panic!("STUB: not implemented") }

    fn set_inputs_from_representable<const N: usize, T: RegisterRepresentable<N>>(
        &mut self,
        reg: u16,
        value: &T,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }

    fn set_holdings_from_representable<const N: usize, T: RegisterRepresentable<N>>(
        &mut self,
        reg: u16,
        value: &T,
    ) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
}
