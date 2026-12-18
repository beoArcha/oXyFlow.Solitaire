use super::stock_memory::StockMemory;
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::{
    DrawCount, FreeCellRules, HintKnowledge, PyramidRules, SuitCount, Variant, YukonRules,
};
use crate::pile::{PileRef, PileSnapshot, TableCard};

fn card(id: u16, rank: Rank) -> Card {
    Card {
        id: CardId(id),
        suit: Suit::Spades,
        rank,
    }
}

fn pile(pile: PileRef, cards: &[(Card, bool)]) -> PileSnapshot {
    PileSnapshot {
        pile,
        cards: cards
            .iter()
            .map(|&(card, face_up)| TableCard { card, face_up })
            .collect(),
    }
}

#[test]
fn memory_is_empty_without_a_draw_to_waste_stock() {
    for variant in [
        Variant::FreeCell(FreeCellRules::Classic),
        Variant::Yukon(YukonRules::Classic),
        Variant::Spider(SuitCount::One),
    ] {
        assert_eq!(
            StockMemory::limit_for(variant, HintKnowledge::Player { stock_memory: 3 }),
            0
        );
    }
    assert_eq!(
        StockMemory::limit_for(Variant::Klondike(DrawCount::One), HintKnowledge::Full),
        0
    );
}

#[test]
fn memory_of_1_3_and_n_with_long_short_and_empty_stock() {
    let long_cards: Vec<(Card, bool)> = (0..24)
        .map(|i| (card(i, Rank::ALL[usize::from(i % 13)]), false))
        .collect();
    let short_cards: Vec<(Card, bool)> = (0..2)
        .map(|i| (card(i, Rank::ALL[usize::from(i)]), false))
        .collect();

    for (stock_cards, name) in [
        (long_cards.as_slice(), "long"),
        (short_cards.as_slice(), "short"),
        (&[][..], "empty"),
    ] {
        for limit in [1usize, 3, usize::from(HintKnowledge::MAX_STOCK_MEMORY)] {
            let mut mem = StockMemory::initial(limit, &[pile(PileRef::Stock, stock_cards)]);
            let mut stock = stock_cards.to_vec();
            let mut waste = Vec::new();
            while let Some((c, _)) = stock.pop() {
                let before_with_top = {
                    let mut s = stock.clone();
                    s.push((c, false));
                    [pile(PileRef::Stock, &s), pile(PileRef::Waste, &waste)]
                };
                waste.push((c, true));
                let after = [pile(PileRef::Stock, &stock), pile(PileRef::Waste, &waste)];
                mem.observe(&before_with_top, &after);
            }
            if !stock_cards.is_empty() {
                let before = [pile(PileRef::Stock, &[]), pile(PileRef::Waste, &waste)];
                let mut recycled_stock = waste.clone();
                recycled_stock.reverse();
                for tc in &mut recycled_stock {
                    tc.1 = false;
                }
                let after = [
                    pile(PileRef::Stock, &recycled_stock),
                    pile(PileRef::Waste, &[]),
                ];
                mem.observe(&before, &after);
                let expected = limit.min(stock_cards.len());
                let slots: Vec<_> = mem.stock_slots().collect();
                assert_eq!(slots.len(), expected, "{name} stock limit {limit}");
                for (idx, c) in slots {
                    assert_eq!(recycled_stock[idx].0, c, "{name} slot {idx}");
                }
            } else {
                assert_eq!(mem.stock_slots().count(), 0);
            }
        }
    }
}

#[test]
fn klondike_draw_three_preserves_triple_phase_and_positions() {
    let mut mem = StockMemory::initial(6, &[pile(PileRef::Stock, &[])]);
    let cards: Vec<Card> = (0..9).map(|i| card(i, Rank::ALL[usize::from(i)])).collect();
    let initial_stock: Vec<(Card, bool)> = cards.iter().map(|&c| (c, false)).collect();
    let mut stock = initial_stock;
    let mut waste = Vec::new();
    for _ in 0..3 {
        let before = [pile(PileRef::Stock, &stock), pile(PileRef::Waste, &waste)];
        let from = stock.len() - 3;
        let mut drawn: Vec<(Card, bool)> = stock.drain(from..).map(|(c, _)| (c, true)).collect();
        drawn.reverse();
        waste.extend(drawn);
        let after = [pile(PileRef::Stock, &stock), pile(PileRef::Waste, &waste)];
        mem.observe(&before, &after);
    }
    let before_play = [pile(PileRef::Stock, &[]), pile(PileRef::Waste, &waste)];
    let played = waste.pop().unwrap().0;
    let after_play = [pile(PileRef::Stock, &[]), pile(PileRef::Waste, &waste)];
    mem.observe(&before_play, &after_play);
    assert!(mem.stock_slots().all(|(_, c)| c != played));

    let before_recycle = after_play;
    let mut recycled = waste.clone();
    recycled.reverse();
    for tc in &mut recycled {
        tc.1 = false;
    }
    let after_recycle = [pile(PileRef::Stock, &recycled), pile(PileRef::Waste, &[])];
    mem.observe(&before_recycle, &after_recycle);

    let before_draw2 = after_recycle;
    let mut stock2 = recycled;
    let mut drawn2: Vec<(Card, bool)> = stock2
        .drain(stock2.len() - 3..)
        .map(|(c, _)| (c, true))
        .collect();
    drawn2.reverse();
    let after_draw2 = [pile(PileRef::Stock, &stock2), pile(PileRef::Waste, &drawn2)];
    mem.observe(&before_draw2, &after_draw2);

    let slots: Vec<_> = mem.stock_slots().collect();
    assert_eq!(slots.len(), 3);
    for (idx, c) in slots {
        assert_eq!(stock2[idx].0, c);
        assert!(idx < 3);
    }
}

#[test]
fn pyramid_tracks_exposed_stock_top_and_recycled_positions() {
    let limit = StockMemory::limit_for(
        Variant::Pyramid(PyramidRules::Relaxed),
        HintKnowledge::Player { stock_memory: 3 },
    );
    let c0 = card(0, Rank::Ace);
    let c1 = card(1, Rank::Two);
    let c2 = card(2, Rank::Three);
    let init = [pile(
        PileRef::Stock,
        &[(c0, false), (c1, false), (c2, true)],
    )];
    let mut mem = StockMemory::initial(limit, &init);
    assert_eq!(mem.stock_card(2), Some(c2));

    let after_draw = [
        pile(PileRef::Stock, &[(c0, false), (c1, true)]),
        pile(PileRef::Waste, &[(c2, true)]),
    ];
    mem.observe(&init, &after_draw);
    assert_eq!(mem.stock_card(1), Some(c1));
    assert_eq!(mem.stock_card(2), None);
}
