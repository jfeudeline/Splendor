use crate::{card::CardId, level::Level};

const SLOTS_PER_LEVEL: usize = 4;
const NUMBER_OF_LEVELS: usize = Level::ALL.len();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot(u8);

impl Slot {
    pub fn new(slot: u8) -> Option<Slot> {
        if (slot as usize) < SLOTS_PER_LEVEL {
            return Some(Slot(slot));
        }
        None
    }
}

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

    pub fn get_at(&self, level: Level, slot: Slot) -> Option<CardId> {
        self.0[level.index()][slot.0 as usize]
    }

    pub fn set_at(&mut self, level: Level, slot: Slot, card: Option<CardId>) {
        self.0[level.index()][slot.0 as usize] = card;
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
        assert_eq!(market.get_at(Level::One, Slot(0)), None);
        assert_eq!(market.get_at(Level::Two, Slot(1)), CardId::from_index(4));
        assert_eq!(market.get_at(Level::Three, Slot(2)), CardId::from_index(9));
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
    fn slot_new_accepts_valid_slots() {
        for slot in 0..SLOTS_PER_LEVEL as u8 {
            assert_eq!(Slot::new(slot), Some(Slot(slot)));
        }
    }

    #[test]
    fn slot_new_rejects_out_of_range() {
        assert_eq!(Slot::new(SLOTS_PER_LEVEL as u8), None);
        assert_eq!(Slot::new(u8::MAX), None);
    }

    #[test]
    fn market_is_twenty_four_bytes() {
        assert_eq!(std::mem::size_of::<Market>(), 24);
    }
}
