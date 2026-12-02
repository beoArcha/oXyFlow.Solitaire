//! Deterministic entertainment RNG and no-repeat celebration picker.

use super::CelebrationId;
use crate::settings::CelebrationFamilies;

#[derive(Debug, Clone, Copy)]
struct EntertainmentRng {
    state: u64,
}

impl EntertainmentRng {
    const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn index(&mut self, len: usize) -> usize {
        if len <= 1 {
            return 0;
        }
        let span = u64::try_from(len).unwrap_or(u64::MAX);
        usize::try_from(self.next_u64() % span).unwrap_or(0)
    }
}

/// Picks win celebrations at random from the allowed families without immediate repeats.
#[derive(Debug, Clone)]
pub struct CelebrationPicker {
    rng: EntertainmentRng,
    last: Option<CelebrationId>,
}

impl CelebrationPicker {
    /// Creates a picker seeded with an entertainment seed separate from deal seeds (T-54).
    pub const fn new(seed: u64) -> Self {
        Self {
            rng: EntertainmentRng::new(seed),
            last: None,
        }
    }

    /// Picks a celebration from `allowed`, never repeating the immediately preceding id. If
    /// `allowed` has every family turned off, all families are treated as allowed.
    pub fn pick(&mut self, allowed: CelebrationFamilies) -> CelebrationId {
        let effective = if allowed.is_empty() {
            CelebrationFamilies::ALL
        } else {
            allowed
        };
        let mut candidates = [CelebrationId::Fireworks1; CelebrationId::ALL.len()];
        let mut count = 0;
        for id in CelebrationId::ALL {
            if effective.contains(id.family()) {
                candidates[count] = id;
                count += 1;
            }
        }
        let pool = &candidates[..count];
        let chosen = pick_without_repeat(&mut self.rng, pool, self.last);
        self.last = Some(chosen);
        chosen
    }
}

fn pick_without_repeat(
    rng: &mut EntertainmentRng,
    pool: &[CelebrationId],
    last: Option<CelebrationId>,
) -> CelebrationId {
    let len = pool.len();
    if len <= 1 {
        return pool.first().copied().unwrap_or_default();
    }
    let last_pos = last.and_then(|prev| pool.iter().position(|id| *id == prev));
    let slot = match last_pos {
        Some(pos) => {
            let pick = rng.index(len - 1);
            if pick >= pos { pick + 1 } else { pick }
        }
        None => rng.index(len),
    };
    pool.get(slot).copied().unwrap_or_default()
}
