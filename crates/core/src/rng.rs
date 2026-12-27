/// SplitMix64: a small deterministic generator. The same seed always produces the same sequence,
/// which keeps games reproducible. Not suitable for cryptography.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub const fn new(seed: u64) -> Rng {
        Rng { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `0..n`. Returns 0 when `n` is 0.
    pub fn below(&mut self, n: u32) -> u32 {
        // Multiply-shift on the high 32 bits. The remaining bias is below 2^-32 per value, which is
        // irrelevant for move selection.
        let high = self.next_u64() >> 32;
        u32::try_from((high * u64::from(n)) >> 32).unwrap_or(0)
    }

    /// An index into a collection of `len` items. Returns 0 when `len` is 0.
    pub fn index(&mut self, len: usize) -> usize {
        let bounded = u32::try_from(len).unwrap_or(u32::MAX);
        self.below(bounded) as usize
    }

    /// An independent generator derived from this one.
    pub fn fork(&mut self) -> Rng {
        Rng::new(self.next_u64() ^ 0xD6E8_FEB8_6659_FD93)
    }
}
