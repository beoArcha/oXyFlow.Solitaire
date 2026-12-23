const LIMB_BITS: u32 = u64::BITS;

/// Fixed-width storage for one packed position. Only widths with a solver user implement it.
pub(in crate::solver_models) trait Word: Copy + Eq {
    const BITS: u32;
    const ZERO: Self;

    fn get(&self, offset: u32, width: u32) -> u64;
    fn set(&mut self, offset: u32, width: u32, value: u64);
}

pub(super) fn low_bits(width: u32) -> u64 {
    1_u64.checked_shl(width).map_or(u64::MAX, |bit| bit - 1)
}

#[inline]
fn get_limbs(limbs: &[u64], offset: u32, width: u32) -> u64 {
    let Ok(limb) = usize::try_from(offset / LIMB_BITS) else {
        return 0;
    };
    let Some(&lo_limb) = limbs.get(limb) else {
        return 0;
    };
    let (bit, lo_bits) = (offset % LIMB_BITS, LIMB_BITS - (offset % LIMB_BITS));
    let lo = lo_limb >> bit;
    if width <= lo_bits {
        return lo & low_bits(width);
    }
    let hi = limbs.get(limb + 1).copied().unwrap_or(0) & low_bits(width - lo_bits);
    lo | hi.checked_shl(lo_bits).unwrap_or(0)
}

#[inline]
fn set_limbs(limbs: &mut [u64], offset: u32, width: u32, value: u64) {
    let Ok(limb) = usize::try_from(offset / LIMB_BITS) else {
        return;
    };
    let (bit, lo_bits) = (offset % LIMB_BITS, LIMB_BITS - (offset % LIMB_BITS));
    let (value, lo_mask) = (value & low_bits(width), low_bits(width.min(lo_bits)));
    if let Some(slot) = limbs.get_mut(limb) {
        *slot = (*slot & !(lo_mask << bit)) | ((value & lo_mask) << bit);
    }
    if width > lo_bits
        && let Some(slot) = limbs.get_mut(limb + 1)
    {
        let hi_mask = low_bits(width - lo_bits);
        *slot = (*slot & !hi_mask) | (value.checked_shr(lo_bits).unwrap_or(0) & hi_mask);
    }
}

impl Word for u64 {
    const BITS: u32 = LIMB_BITS;
    const ZERO: Self = 0;

    fn get(&self, offset: u32, width: u32) -> u64 {
        self.checked_shr(offset).unwrap_or(0) & low_bits(width)
    }

    fn set(&mut self, offset: u32, width: u32, value: u64) {
        let mask = low_bits(width);
        let Some(shifted_mask) = mask.checked_shl(offset) else {
            return;
        };
        *self = (*self & !shifted_mask) | (value & mask).checked_shl(offset).unwrap_or(0);
    }
}

macro_rules! impl_limb_word {
    ($ty:ty, $limbs:expr) => {
        impl Word for $ty {
            const BITS: u32 = $limbs * LIMB_BITS;
            const ZERO: Self = [0; $limbs];
            fn get(&self, offset: u32, width: u32) -> u64 {
                get_limbs(self, offset, width)
            }
            fn set(&mut self, offset: u32, width: u32, value: u64) {
                set_limbs(self, offset, width, value);
            }
        }
    };
}

impl_limb_word!([u64; 2], 2);
impl_limb_word!([u64; 3], 3);
