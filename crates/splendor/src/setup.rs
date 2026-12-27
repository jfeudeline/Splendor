use game_core::rng::{rng_from_seed, shuffle};

use crate::{
    card::CardId, config::Config, level::Level, market::Market, noble::NobleId, state::State,
};

fn decks(seed: u64) -> [Vec<CardId>; 3] {
    let mut rng = rng_from_seed(seed);
    let mut cards_level1: Vec<CardId> = (0..40)
        .into_iter()
        .map(|i| CardId::new(i as u8).unwrap())
        .collect();
    let mut cards_level2: Vec<CardId> = (40..70)
        .into_iter()
        .map(|i| CardId::new(i as u8).unwrap())
        .collect();
    let mut cards_level3: Vec<CardId> = (70..90)
        .into_iter()
        .map(|i| CardId::new(i as u8).unwrap())
        .collect();
    shuffle(&mut rng, &mut cards_level1);
    shuffle(&mut rng, &mut cards_level2);
    shuffle(&mut rng, &mut cards_level3);
    [cards_level1, cards_level2, cards_level3]
}

fn nobles(seed: u64, config: Config) -> Vec<NobleId> {
    let mut rng = rng_from_seed(seed);
    let mut nobles: Vec<NobleId> = (0..10)
        .into_iter()
        .map(|i| NobleId::new(i as u8).unwrap())
        .collect();
    shuffle(&mut rng, &mut nobles);
    nobles[0..config.noble_count() as usize].to_vec()
}

pub fn setup(seed: u64, config: Config) -> State {
    let mut decks = decks(seed);
    let mut market = Market::default();
    for level in Level::ALL {
        for slot in 0..4 {
            let card = decks[level.index()].pop();
            market.set_at(level, slot, card);
        }
    }

    let nobles = &nobles(seed, config);
    State::new(config, [&decks[0], &decks[1], &decks[2]], nobles, market)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_same_decks() {
        let first = decks(42);
        let second = decks(42);
        assert_eq!(first, second);
    }

    #[test]
    fn different_seed_gives_different_decks() {
        let first = decks(1);
        let second = decks(2);
        assert_ne!(first, second);
    }

    #[test]
    fn each_deck_keeps_its_cards() {
        let decks = decks(42);

        let mut level1: Vec<CardId> = decks[0].clone();
        level1.sort_by_key(|c| c.get());
        assert_eq!(
            level1.iter().map(|c| c.get()).collect::<Vec<_>>(),
            (0..40).collect::<Vec<_>>()
        );

        let mut level2: Vec<CardId> = decks[1].clone();
        level2.sort_by_key(|c| c.get());
        assert_eq!(
            level2.iter().map(|c| c.get()).collect::<Vec<_>>(),
            (40..70).collect::<Vec<_>>()
        );

        let mut level3: Vec<CardId> = decks[2].clone();
        level3.sort_by_key(|c| c.get());
        assert_eq!(
            level3.iter().map(|c| c.get()).collect::<Vec<_>>(),
            (70..90).collect::<Vec<_>>()
        );
    }

    #[test]
    fn decks_have_expected_sizes() {
        let decks = decks(42);
        assert_eq!(decks[0].len(), 40);
        assert_eq!(decks[1].len(), 30);
        assert_eq!(decks[2].len(), 20);
    }

    #[test]
    fn setup_preserves_all_cards_per_level() {
        let config = Config {
            players: crate::player_count::PlayerCount::Four,
        };
        let state = setup(42, config);

        // Pour chaque niveau, les cartes du marché + celles restées dans le deck
        // doivent couvrir exactement toutes les cartes du niveau (ni perte, ni doublon).
        for level in Level::ALL {
            let expected: Vec<u8> = match level {
                Level::One => (0..40).collect(),
                Level::Two => (40..70).collect(),
                Level::Three => (70..90).collect(),
            };

            let mut collected = Vec::new();

            // Les 4 cartes visibles du marché.
            let mut state = state;
            for slot in 0..4 {
                let card = state.market().get_at(level, slot).unwrap();
                collected.push(card.get());
            }

            // Le reste du deck, en vidant la pioche.
            while !state.decks().is_empty(level) {
                let card = state.decks().draw(level).unwrap();
                collected.push(card.get());
            }

            collected.sort_unstable();
            assert_eq!(collected, expected, "level {level:?}");
        }
    }
}
