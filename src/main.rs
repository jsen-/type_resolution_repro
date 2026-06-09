use inner::{Bits, TryFromBits};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Abcd {}

impl TryFromBits for Abcd {
    const BITS: u8 = 4;
    type Inner = <Bits<{ <Self as TryFromBits>::BITS }> as TryFromBits>::Inner; // should be `u8`
}

pub trait ConvFrom<Src>: Sized {}
impl<T> ConvFrom<T> for T {}
impl ConvFrom<<Self as TryFromBits>::Inner> for Abcd {}

fn main() {
    assert_eq!(std::any::type_name::<<Abcd as TryFromBits>::Inner>(), "u8") // ok
}
