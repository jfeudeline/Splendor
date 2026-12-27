use crate::{card::CardId, level::Level};

const SLOTS_PER_LEVEL: usize = 4;
const NUMBER_OF_LEVELS: usize = Level::ALL.len();

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct Market([[Option<CardId>; SLOTS_PER_LEVEL]; NUMBER_OF_LEVELS]);

impl Market {
    pub fn get_level(&self, level: Level) -> [Option<CardId>; SLOTS_PER_LEVEL] {
        match level {
            Level::One => self.0[0],
            Level::Two => self.0[1],
            Level::Three => self.0[2],
        }
    }

    pub fn get_at(&self, level: Level, slot: usize) -> Option<CardId> {
        if slot < SLOTS_PER_LEVEL {
            return self.0[level.index()][slot];
        }
        None
    }

    pub fn set_at(&mut self, level: Level, slot: usize, card: Option<CardId>) {
        self.0[level.index()][slot] = card;
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::card::CardId;

    fn sample_market() -> Market {
        Market([
            [
                None,
                CardId::from_index(0),
                CardId::from_index(1),
                CardId::from_index(2),
            ],
            [
                CardId::from_index(3),
                CardId::from_index(4),
                CardId::from_index(5),
                CardId::from_index(6),
            ],
            [
                CardId::from_index(7),
                CardId::from_index(8),
                CardId::from_index(9),
                CardId::from_index(10),
            ],
        ])
    }

    #[test]
    fn get_at_gives_the_right_card() {
        let market = sample_market();
        assert_eq!(market.get_at(Level::One, 0), None);
        assert_eq!(market.get_at(Level::Two, 1), CardId::from_index(4));
        assert_eq!(market.get_at(Level::Three, 2), CardId::from_index(9));
    }

    #[test]
    fn get_level_gives_the_right_cards() {
        let market = sample_market();
        assert_eq!(
            market.get_level(Level::Two),
            [
                CardId::from_index(3),
                CardId::from_index(4),
                CardId::from_index(5),
                CardId::from_index(6),
            ]
        );
        assert_eq!(
            market.get_level(Level::Three),
            [
                CardId::from_index(7),
                CardId::from_index(8),
                CardId::from_index(9),
                CardId::from_index(10),
            ]
        );
    }

    #[test]
    fn market_is_twenty_four_bytes() {
        assert_eq!(std::mem::size_of::<Market>(), 24);
    }
}
