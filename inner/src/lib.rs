pub trait TryFromBits: Sized {
    const BITS: u8;
    type Inner;
}

pub struct Bits<const N: u8>(<Self as TryFromBits>::Inner)
where
    Self: TryFromBits;

impl TryFromBits for Bits<4> {
    const BITS: u8 = 4;
    type Inner = u8;
}
