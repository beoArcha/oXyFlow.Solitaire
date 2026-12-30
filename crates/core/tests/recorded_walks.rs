//! Recorded walks: Klondike and the Yukon family play fixed random walks and the digest of what
//! the engine answers is pinned, so a change inside the engine cannot move a deal, the order of
//! the legal moves, a refusal, a hint or a finish without breaking this test.
//!
//! A transfer that names the stock is never tried here; the tests of each game say how it is
//! refused.

use oxysol_core::{
    DrawCount, Game, GameOptions, HintKnowledge, Move, MoveError, PileRef, PileSnapshot,
    SplitMix64, StockPasses, Variant, YukonRules, game::deal_with,
};

/// Every deal of these seeds is walked with random moves.
const SEEDS: u64 = 200;
const STEPS: usize = 100;
/// Every deal of these seeds is played by the hints, which bring many of them to a finish.
const HINT_SEEDS: u64 = 40;
const HINT_STEPS: usize = 150;
/// Hints that know every card look ahead and cost far more than a move, so few are recorded.
const FULL_HINT_SEEDS: u64 = 2;
const FULL_HINT_EVERY: usize = 3;
/// Deals played with the waste first, until few cards are left in the stock and the waste. Only
/// then can the stock bring nothing useful, which neither of the other walks reaches; these seeds
/// were searched for because in Klondike with one card a turn they do.
const DRAINING_SEEDS: [u64; 6] = [25, 44, 90, 108, 159, 264];
const DRAINING_STEPS: usize = 300;
const REFUSALS_PER_STEP: usize = 4;
const COUNTS: [u8; 5] = [0, 1, 2, 4, 200];
const MISSING: [PileRef; 4] = [
    PileRef::Tableau(7),
    PileRef::Foundation(4),
    PileRef::Cell(0),
    PileRef::Pyramid { row: 0, index: 0 },
];

/// What the walks of one rule set gave: a digest of every answer, and how often the rare things
/// happened, which says that the walks reach them.
#[derive(Debug, PartialEq, Eq)]
struct Record {
    digest: Digest,
    passes_exhausted: usize,
    finishes: usize,
    /// Positions where the stock can be turned and the hint does not name it.
    idle_stocks: usize,
}

/// FNV-1a over the answers of a game, which gives the same number on every platform.
#[derive(Debug, PartialEq, Eq)]
struct Digest(u64);

impl Digest {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    fn bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(Self::PRIME);
        }
    }

    fn pile(&mut self, pile: PileRef) {
        let code = match pile {
            PileRef::Stock => [0, 0, 0],
            PileRef::Waste => [1, 0, 0],
            PileRef::Foundation(index) => [2, index, 0],
            PileRef::Tableau(index) => [3, index, 0],
            PileRef::Cell(index) => [4, index, 0],
            PileRef::Pyramid { row, index } => [5, row, index],
        };
        self.bytes(&code);
    }

    fn piles(&mut self, piles: &[PileSnapshot]) {
        for snapshot in piles {
            self.pile(snapshot.pile);
            self.bytes(&snapshot.cards.len().to_le_bytes()[..2]);
            for card in &snapshot.cards {
                self.bytes(&card.card.id.0.to_le_bytes());
                self.bytes(&[u8::from(card.face_up)]);
            }
        }
    }

    fn moves(&mut self, moves: &[Move]) {
        self.bytes(&moves.len().to_le_bytes()[..2]);
        for &mv in moves {
            match mv {
                Move::Transfer { from, to, count } => {
                    self.pile(from);
                    self.pile(to);
                    self.bytes(&[count]);
                }
                other => self.bytes(format!("{other:?}").as_bytes()),
            }
        }
    }

    fn answer(&mut self, answer: Result<(), MoveError>) {
        self.bytes(format!("{answer:?}").as_bytes());
    }
}

struct Walk<'a> {
    seed: u64,
    game: Box<dyn Game>,
    rng: SplitMix64,
    record: &'a mut Record,
}

impl<'a> Walk<'a> {
    fn new(variant: Variant, options: GameOptions, seed: u64, record: &'a mut Record) -> Self {
        Self {
            seed,
            game: deal_with(variant, seed, options),
            rng: SplitMix64::new(seed),
            record,
        }
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.rng.below(items.len() as u64) as usize]
    }

    /// The table, the legal moves in their order, the stock counters and the finish.
    fn read_position(&mut self) -> Vec<Move> {
        let legal = self.game.legal_moves();
        let finish = self.game.forced_finish();
        self.record.finishes += usize::from(finish.is_some());
        let digest = &mut self.record.digest;
        digest.piles(&self.game.piles());
        digest.moves(&legal);
        digest.bytes(format!("{:?}", self.game.stock_status()).as_bytes());
        digest.moves(&finish.unwrap_or_default());
        legal
    }

    fn try_move(&mut self, mv: Move) {
        let mut copy = self.game.fork();
        let answer = copy.apply(mv);
        self.record.passes_exhausted += usize::from(answer == Err(MoveError::PassesExhausted));
        self.record.digest.answer(answer);
        self.record.digest.piles(&copy.piles());
    }

    /// Moves of any two piles and any count, most of them refused, and the stock.
    fn try_others(&mut self) {
        let mut piles: Vec<PileRef> = self.game.piles().iter().map(|pile| pile.pile).collect();
        piles.extend(MISSING);
        piles.push(PileRef::Waste);
        piles.retain(|&pile| pile != PileRef::Stock);
        for _ in 0..REFUSALS_PER_STEP {
            let (from, to) = (self.pick(&piles), self.pick(&piles));
            let count = self.pick(&COUNTS);
            self.try_move(Move::Transfer { from, to, count });
        }
        self.try_move(Move::Stock);
    }

    /// Turns the stock about every second time, so that the walks reach the limit of the passes.
    fn next_random(&mut self, legal: &[Move]) -> Move {
        if legal.contains(&Move::Stock) && self.rng.below(2) == 0 {
            Move::Stock
        } else {
            self.pick(legal)
        }
    }

    fn read_hints(&mut self, legal: &[Move]) -> Vec<Move> {
        let hints = self.game.hint_candidates(HintKnowledge::Rules);
        let idle = legal.contains(&Move::Stock) && !hints.contains(&Move::Stock);
        self.record.idle_stocks += usize::from(idle);
        self.record.digest.moves(&hints);
        hints
    }

    fn random_moves(&mut self) {
        for _ in 0..STEPS {
            let legal = self.read_position();
            self.try_others();
            if legal.is_empty() {
                break;
            }
            let mv = self.next_random(&legal);
            assert_eq!(self.game.apply(mv), Ok(()), "{mv:?}");
        }
    }

    fn next_draining(&mut self, legal: &[Move]) -> Move {
        let forward: Vec<Move> = legal.iter().copied().filter(is_no_take_back).collect();
        let waste: Vec<Move> = forward.iter().copied().filter(is_from_waste).collect();
        let can_turn = legal.contains(&Move::Stock);
        if !waste.is_empty() {
            self.pick(&waste)
        } else if can_turn && (forward.is_empty() || self.rng.below(2) == 0) {
            Move::Stock
        } else if !forward.is_empty() {
            self.pick(&forward)
        } else {
            self.pick(legal)
        }
    }

    fn draining_moves(&mut self) {
        for _ in 0..DRAINING_STEPS {
            let legal = self.read_position();
            self.read_hints(&legal);
            if legal.is_empty() {
                break;
            }
            let mv = self.next_draining(&legal);
            assert_eq!(self.game.apply(mv), Ok(()), "{mv:?}");
        }
    }

    /// Plays the first hint of the game's rules, or a random move where the rules have none.
    fn hinted_moves(&mut self) {
        let record_full = self.seed < FULL_HINT_SEEDS;
        for step in 0..HINT_STEPS {
            let legal = self.read_position();
            let hints = self.read_hints(&legal);
            if record_full && step % FULL_HINT_EVERY == 0 {
                let full = self.game.hint_candidates(HintKnowledge::Full);
                self.record.digest.moves(&full);
            }
            if legal.is_empty() {
                break;
            }
            let hint = hints.first().copied();
            let mv = hint.unwrap_or_else(|| self.next_random(&legal));
            assert_eq!(self.game.apply(mv), Ok(()), "{mv:?}");
        }
    }
}

fn is_no_take_back(mv: &Move) -> bool {
    matches!(mv, Move::Transfer { from, .. } if !from.is_foundation())
}

fn is_from_waste(mv: &Move) -> bool {
    matches!(mv, Move::Transfer { from, .. } if *from == PileRef::Waste)
}

fn record(variant: Variant, options: GameOptions) -> Record {
    let mut record = Record {
        digest: Digest(Digest::OFFSET),
        passes_exhausted: 0,
        finishes: 0,
        idle_stocks: 0,
    };
    for seed in 0..SEEDS {
        Walk::new(variant, options, seed, &mut record).random_moves();
    }
    for seed in 0..HINT_SEEDS {
        Walk::new(variant, options, seed, &mut record).hinted_moves();
    }
    for seed in DRAINING_SEEDS {
        Walk::new(variant, options, seed, &mut record).draining_moves();
    }
    record
}

fn assert_recorded(variant: Variant, options: GameOptions, pinned: (u64, usize, usize, usize)) {
    let (digest, passes_exhausted, finishes, idle_stocks) = pinned;
    let expected = Record {
        digest: Digest(digest),
        passes_exhausted,
        finishes,
        idle_stocks,
    };
    assert_eq!(
        record(variant, options),
        expected,
        "{variant:?} {options:?}"
    );
}

fn klondike(
    draw: DrawCount,
    passes: StockPasses,
    any_empty: bool,
    pinned: (u64, usize, usize, usize),
) {
    let options = GameOptions {
        klondike_passes: passes,
        klondike_any_empty: any_empty,
        ..GameOptions::DEFAULT
    };
    assert_recorded(Variant::Klondike(draw), options, pinned);
}

fn yukon_family(rules: YukonRules, pinned: (u64, usize, usize, usize)) {
    assert_recorded(Variant::Yukon(rules), GameOptions::DEFAULT, pinned);
}

#[test]
fn klondike_draw_one_without_a_limit() {
    klondike(
        DrawCount::One,
        StockPasses::Unlimited,
        false,
        (0x0cfb_cb9b_e909_e50b, 0, 94, 408),
    );
}

#[test]
fn klondike_draw_one_without_a_limit_and_any_card_on_an_empty_column() {
    klondike(
        DrawCount::One,
        StockPasses::Unlimited,
        true,
        (0x912f_307e_6e5b_c075, 0, 169, 0),
    );
}

#[test]
fn klondike_draw_one_with_three_passes() {
    klondike(
        DrawCount::One,
        StockPasses::Three,
        false,
        (0xadb6_43f0_fc01_d772, 962, 196, 11),
    );
}

#[test]
fn klondike_draw_one_with_three_passes_and_any_card_on_an_empty_column() {
    klondike(
        DrawCount::One,
        StockPasses::Three,
        true,
        (0xf54a_4130_b9d1_275c, 747, 123, 0),
    );
}

#[test]
fn klondike_draw_one_with_one_pass() {
    klondike(
        DrawCount::One,
        StockPasses::One,
        false,
        (0x854a_3018_5215_6045, 9620, 15, 0),
    );
}

#[test]
fn klondike_draw_one_with_one_pass_and_any_card_on_an_empty_column() {
    klondike(
        DrawCount::One,
        StockPasses::One,
        true,
        (0x7739_e6c3_08e6_560c, 10285, 88, 0),
    );
}

#[test]
fn klondike_draw_three_without_a_limit() {
    klondike(
        DrawCount::Three,
        StockPasses::Unlimited,
        false,
        (0x1e5a_93f2_8790_3c6b, 0, 40, 0),
    );
}

#[test]
fn klondike_draw_three_without_a_limit_and_any_card_on_an_empty_column() {
    klondike(
        DrawCount::Three,
        StockPasses::Unlimited,
        true,
        (0xbc6b_0aff_e31b_e2aa, 0, 243, 0),
    );
}

#[test]
fn klondike_draw_three_with_three_passes() {
    klondike(
        DrawCount::Three,
        StockPasses::Three,
        false,
        (0xe19b_4138_57b5_3552, 9017, 9, 0),
    );
}

#[test]
fn klondike_draw_three_with_three_passes_and_any_card_on_an_empty_column() {
    klondike(
        DrawCount::Three,
        StockPasses::Three,
        true,
        (0x0242_53cc_5cbd_ac75, 8719, 86, 0),
    );
}

#[test]
fn klondike_draw_three_with_one_pass() {
    klondike(
        DrawCount::Three,
        StockPasses::One,
        false,
        (0x929d_da03_2e6b_9fe2, 9772, 0, 0),
    );
}

#[test]
fn klondike_draw_three_with_one_pass_and_any_card_on_an_empty_column() {
    klondike(
        DrawCount::Three,
        StockPasses::One,
        true,
        (0xb0ef_38d1_7258_f8c9, 10707, 22, 0),
    );
}

#[test]
fn yukon() {
    yukon_family(YukonRules::Classic, (0xbe5c_d1a5_f1cc_14df, 0, 370, 0));
}

#[test]
fn russian_solitaire() {
    yukon_family(YukonRules::Russian, (0x3966_3897_c47c_971d, 0, 177, 0));
}

#[test]
fn alaska() {
    yukon_family(YukonRules::Alaska, (0x460c_8e3e_d370_cb67, 0, 108, 0));
}

#[test]
fn moosehide() {
    yukon_family(YukonRules::Moosehide, (0x7553_e8cc_0b94_138d, 0, 1134, 0));
}

#[test]
fn australian_patience() {
    yukon_family(YukonRules::Australian, (0x6702_ffb1_f343_011a, 0, 54, 0));
}
