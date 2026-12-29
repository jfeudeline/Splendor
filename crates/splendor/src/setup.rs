use game_core::rng::{rng_from_seed, shuffle};
use rand_chacha::ChaCha8Rng;

use crate::{
    card::CardId, catalog::catalog, config::Config, level::Level, market::Market, market::Slot,
    noble::NobleId, state::State,
};

fn cards_of_level(level: Level) -> Vec<CardId> {
    catalog()
        .cards
        .iter()
        .enumerate()
        .filter(|(_, card)| card.level == level)
        .map(|(i, _)| CardId::from_index(i).unwrap())
        .collect()
}

fn decks(rng: &mut ChaCha8Rng) -> [Vec<CardId>; 3] {
    let mut cards_level1 = cards_of_level(Level::One);
    let mut cards_level2 = cards_of_level(Level::Two);
    let mut cards_level3 = cards_of_level(Level::Three);

    shuffle(rng, &mut cards_level1);
    shuffle(rng, &mut cards_level2);
    shuffle(rng, &mut cards_level3);
    [cards_level1, cards_level2, cards_level3]
}

fn nobles(rng: &mut ChaCha8Rng, config: Config) -> Vec<NobleId> {
    let mut res: Vec<NobleId> = catalog()
        .nobles
        .iter()
        .enumerate()
        .map(|(i, _)| NobleId::from_index(i).unwrap())
        .collect();

    shuffle(rng, &mut res);
    res.truncate(config.noble_count() as usize);
    res
}

pub fn setup(seed: u64, config: Config) -> State {
    let mut rng = rng_from_seed(seed);

    let mut decks = decks(&mut rng);
    let mut market = Market::default();
    for level in Level::ALL {
        for slot in 0..4 {
            let card = decks[level.index()].pop();
            market.set_at(level, Slot::new(slot).expect("Slot invalide"), card);
        }
    }

    State::new(
        config,
        [&decks[0], &decks[1], &decks[2]],
        &nobles(&mut rng, config),
        market,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::market::Slot;

    #[test]
    fn same_seed_gives_same_decks() {
        let first = decks(&mut rng_from_seed(42));
        let second = decks(&mut rng_from_seed(42));
        assert_eq!(first, second);
    }

    #[test]
    fn different_seed_gives_different_decks() {
        let first = decks(&mut rng_from_seed(1));
        let second = decks(&mut rng_from_seed(2));
        assert_ne!(first, second);
    }

    #[test]
    fn each_deck_keeps_its_cards() {
        let decks = decks(&mut rng_from_seed(42));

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
        let decks = decks(&mut rng_from_seed(42));
        assert_eq!(decks[0].len(), 40);
        assert_eq!(decks[1].len(), 30);
        assert_eq!(decks[2].len(), 20);
    }

    #[test]
    fn setup_preserves_all_cards_per_level() {
        let config = Config {
            players: crate::player_count::PlayerCount::Four,
        };
        let mut state = setup(42, config);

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
            for s in 0..4 {
                let card = state
                    .market()
                    .get_at(level, Slot::new(s).expect("Slot invalide"))
                    .unwrap();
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
