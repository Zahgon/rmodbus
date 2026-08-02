use crate::ErrorKind;

#[allow(clippy::module_name_repetitions)]
pub trait VectorTrait<T: Copy> {
    fn push(&mut self, value: T) -> Result<(), ErrorKind>;
    fn extend(&mut self, other: &[T]) -> Result<(), ErrorKind>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
    fn clear(&mut self);
    fn cut_end(&mut self, len_to_cut: usize, value: T);
    fn as_slice(&self) -> &[T];
    fn as_mut_slice(&mut self) -> &mut [T];
    fn resize(&mut self, new_len: usize, value: T) -> Result<(), ErrorKind>;
    fn replace(&mut self, index: usize, value: T);
}

#[cfg(all(feature = "alloc", not(feature = "std")))]
extern crate alloc;
#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::vec::Vec;
#[cfg(all(feature = "std", not(feature = "alloc")))]
use std::vec::Vec;

#[cfg(any(feature = "alloc", feature = "std"))]
impl<T: Copy> VectorTrait<T> for Vec<T> {
    #[inline]
    fn push(&mut self, value: T) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    #[inline]
    fn extend(&mut self, values: &[T]) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    #[inline]
    fn len(&self) -> usize { panic!("STUB: not implemented") }
    #[inline]
    fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
    #[inline]
    fn clear(&mut self) { panic!("STUB: not implemented") }
    fn cut_end(&mut self, len_to_cut: usize, value: T) { panic!("STUB: not implemented") }
    #[inline]
    fn as_slice(&self) -> &[T] { panic!("STUB: not implemented") }
    #[inline]
    fn as_mut_slice(&mut self) -> &mut [T] { panic!("STUB: not implemented") }
    #[inline]
    fn resize(&mut self, new_len: usize, value: T) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    #[inline]
    fn replace(&mut self, index: usize, value: T) { panic!("STUB: not implemented") }
}

#[cfg(any(feature = "fixedvec", test))]
use fixedvec::FixedVec;

#[cfg(any(feature = "fixedvec", test))]
impl<T: Copy> VectorTrait<T> for FixedVec<'_, T> {
    #[inline]
    fn push(&mut self, value: T) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    #[inline]
    fn extend(&mut self, values: &[T]) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    #[inline]
    fn len(&self) -> usize { panic!("STUB: not implemented") }
    #[inline]
    fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
    #[inline]
    fn clear(&mut self) { panic!("STUB: not implemented") }
    fn cut_end(&mut self, len_to_cut: usize, value: T) { panic!("STUB: not implemented") }
    #[inline]
    fn as_slice(&self) -> &[T] { panic!("STUB: not implemented") }
    #[inline]
    fn as_mut_slice(&mut self) -> &mut [T] { panic!("STUB: not implemented") }
    #[inline]
    fn resize(&mut self, new_len: usize, value: T) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    #[inline]
    fn replace(&mut self, index: usize, value: T) { panic!("STUB: not implemented") }
}

#[cfg(feature = "heapless")]
use heapless::Vec as HeaplessVec;

#[cfg(feature = "heapless")]
impl<T: Copy, const N: usize> VectorTrait<T> for HeaplessVec<T, N> {
    #[inline]
    fn push(&mut self, value: T) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    #[inline]
    fn extend(&mut self, values: &[T]) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    #[inline]
    fn len(&self) -> usize { panic!("STUB: not implemented") }
    #[inline]
    fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
    #[inline]
    fn clear(&mut self) { panic!("STUB: not implemented") }
    fn cut_end(&mut self, len_to_cut: usize, value: T) { panic!("STUB: not implemented") }
    #[inline]
    fn as_slice(&self) -> &[T] { panic!("STUB: not implemented") }
    #[inline]
    fn as_mut_slice(&mut self) -> &mut [T] { panic!("STUB: not implemented") }
    #[inline]
    fn resize(&mut self, new_len: usize, value: T) -> Result<(), ErrorKind> { panic!("STUB: not implemented") }
    #[inline]
    fn replace(&mut self, index: usize, value: T) { panic!("STUB: not implemented") }
}
