use core::ops::BitXor;

// Const validation trait for compile time check with max of 3.
trait UpTo3<const N: u32> {}

impl UpTo3<0> for () {}
impl UpTo3<1> for () {}
impl UpTo3<2> for () {}
impl UpTo3<3> for () {}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct U32x4(pub [u32; 4]);

impl U32x4 {
    /*
    #[inline(always)]
    fn wrapping_add(self, rhs: Self) -> Self {
        let mut result = [0u32; 4];
        (0..4).for_each(|i| {
            result[i] = self.0[i].wrapping_add(rhs.0[i]);
        });
        Self(result)
    }

    #[inline(always)]
    fn rotate_left(self, n: u32) -> Self {
        let mut result = [0u32; 4];
        (0..4).for_each(|i| {
            result[i] = self.0[i].rotate_left(n);
        });
        Self(result)
    }

    #[inline(always)]
    fn rotate_elements_left<const N: u32>(self) -> Self
    where
        (): UpTo3<N>,
    {
        match N {
            1 => Self([self.0[1], self.0[2], self.0[3], self.0[0]]),
            2 => Self([self.0[2], self.0[3], self.0[0], self.0[1]]),
            3 => Self([self.0[3], self.0[0], self.0[1], self.0[2]]),
            _ => self, // Rotate by 0 is a no-op.
        }
    }

    #[inline(always)]
    fn rotate_elements_right<const N: u32>(self) -> Self
    where
        (): UpTo3<N>,
    {
        match N {
            1 => Self([self.0[3], self.0[0], self.0[1], self.0[2]]),
            2 => Self([self.0[2], self.0[3], self.0[0], self.0[1]]),
            3 => Self([self.0[1], self.0[2], self.0[3], self.0[0]]),
            _ => self, // Rotate by 0 is a no-op.
        }
    }

    #[inline(always)]
    fn to_le_bytes(self) -> [u8; 16] {
        let mut bytes = [0u8; 16];
        (0..4).for_each(|i| {
            bytes[i * 4..(i + 1) * 4].copy_from_slice(&self.0[i].to_le_bytes());
        });
        bytes
    }
    */
}

impl BitXor for U32x4 {
    type Output = Self;

    #[inline(always)]
    fn bitxor(self, rhs: Self) -> Self {
        let mut result = [0u32; 4];
        (0..4).for_each(|i| {

            result[i] = self.0[i] ^ rhs.0[i];

        });
        Self(result)
    }
} 
