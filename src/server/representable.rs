
#[allow(clippy::module_name_repetitions)]
pub trait RegisterRepresentable<const N: usize> {
    
    fn to_registers_sequential(&self) -> [u16; N];
    
    fn from_registers_sequential(value: &[u16; N]) -> Self;
}

pub trait RegisterBuffer<const N: usize, T: RegisterRepresentable<N>> {
    
    fn to_represented(&self) -> T;
    
    fn from_represented(value: &T) -> Self;
    
    fn copy_from_represented(&mut self, value: &T);
}

impl<const N: usize, T: RegisterRepresentable<N>> RegisterBuffer<N, T> for [u16; N] {
    fn to_represented(&self) -> T { panic!("STUB: not implemented") }
    fn from_represented(value: &T) -> Self { panic!("STUB: not implemented") }
    fn copy_from_represented(&mut self, value: &T) { panic!("STUB: not implemented") }
}

pub mod representations {
    
    use super::RegisterRepresentable;
    #[cfg(feature = "with_bincode")]
    use bincode::{Decode, Encode};
    #[cfg(feature = "with_serde")]
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[cfg_attr(feature = "with_serde", derive(Deserialize, Serialize))]
    #[cfg_attr(feature = "with_bincode", derive(Decode, Encode))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub struct U32BigEndian(pub u32);
    impl RegisterRepresentable<2> for U32BigEndian {
        #[allow(clippy::cast_possible_truncation)]
        fn to_registers_sequential(&self) -> [u16; 2] { panic!("STUB: not implemented") }
        fn from_registers_sequential(value: &[u16; 2]) -> Self { panic!("STUB: not implemented") }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[cfg_attr(feature = "with_serde", derive(Deserialize, Serialize))]
    #[cfg_attr(feature = "with_bincode", derive(Decode, Encode))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub struct U32LittleEndian(pub u32);
    impl RegisterRepresentable<2> for U32LittleEndian {
        #[allow(clippy::cast_possible_truncation)]
        fn to_registers_sequential(&self) -> [u16; 2] { panic!("STUB: not implemented") }
        fn from_registers_sequential(value: &[u16; 2]) -> Self { panic!("STUB: not implemented") }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[cfg_attr(feature = "with_serde", derive(Deserialize, Serialize))]
    #[cfg_attr(feature = "with_bincode", derive(Decode, Encode))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub struct U64BigEndian(pub u64);
    impl RegisterRepresentable<4> for U64BigEndian {
        #[allow(clippy::cast_possible_truncation)]
        fn to_registers_sequential(&self) -> [u16; 4] { panic!("STUB: not implemented") }
        fn from_registers_sequential(value: &[u16; 4]) -> Self { panic!("STUB: not implemented") }
    }
    
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[cfg_attr(feature = "with_serde", derive(Deserialize, Serialize))]
    #[cfg_attr(feature = "with_bincode", derive(Decode, Encode))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub struct U64LittleEndian(pub u64);
    impl RegisterRepresentable<4> for U64LittleEndian {
        #[allow(clippy::cast_possible_truncation)]
        fn to_registers_sequential(&self) -> [u16; 4] { panic!("STUB: not implemented") }
        fn from_registers_sequential(value: &[u16; 4]) -> Self { panic!("STUB: not implemented") }
    }

    #[cfg(test)]
    mod tests {
        use super::super::RegisterBuffer;
        #[allow(clippy::wildcard_imports)]
        use super::*;
        #[test]
        fn test_u32_big_small_endian() {
            let value: u32 = 0x1111_2222;
            let big_endian = U32BigEndian(value).to_registers_sequential();
            assert_eq!(
                <[u16; 2] as RegisterBuffer<2, U32BigEndian>>::to_represented(&big_endian),
                U32BigEndian(value)
            );
            let little_endian = U32LittleEndian(value).to_registers_sequential();
            assert_eq!(
                <[u16; 2] as RegisterBuffer<2, U32LittleEndian>>::to_represented(&little_endian),
                U32LittleEndian(value)
            );
            assert_eq!(big_endian[0], little_endian[1]);
            assert_eq!(big_endian[1], little_endian[0]);

            assert_eq!(little_endian[0], 0x2222u16);
            assert_eq!(little_endian[1], 0x1111u16);
        }
        #[test]
        fn test_u64_big_small_endian() {
            let value: u64 = 0x1111_2222_3333_4444;
            let big_endian = U64BigEndian(value).to_registers_sequential();
            assert_eq!(
                <[u16; 4] as RegisterBuffer<4, U64BigEndian>>::to_represented(&big_endian),
                U64BigEndian(value)
            );
            let little_endian = U64LittleEndian(value).to_registers_sequential();
            assert_eq!(
                <[u16; 4] as RegisterBuffer<4, U64LittleEndian>>::to_represented(&little_endian),
                U64LittleEndian(value)
            );
            assert_eq!(big_endian[0], little_endian[3]);
            assert_eq!(big_endian[1], little_endian[2]);
            assert_eq!(big_endian[2], little_endian[1]);
            assert_eq!(big_endian[3], little_endian[0]);

            assert_eq!(little_endian[0], 0x4444u16);
            assert_eq!(little_endian[1], 0x3333u16);
            assert_eq!(little_endian[2], 0x2222u16);
            assert_eq!(little_endian[3], 0x1111u16);
        }
    }
}
