use crate::card::CardId;
use crate::level::Level;

const NUMBER_OF_LEVELS: usize = Level::ALL.len();
const MAX_SIZE_OF_DECK: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Deck {
    cards: [CardId; MAX_SIZE_OF_DECK],
    top: u8,
    size: u8,
}

impl Deck {
    fn new(cards: &[CardId]) -> Deck {
        if cards.len() > MAX_SIZE_OF_DECK {
            panic!("taille de deck non valide");
        }
        // Valeurs de remplissage jamais lues grâce à size
        let mut deck: [CardId; MAX_SIZE_OF_DECK] = [CardId::new(0).unwrap(); MAX_SIZE_OF_DECK];
        for (i, card_id) in cards.iter().enumerate() {
            deck[i] = *card_id;
        }
        Deck {
            cards: deck,
            top: 0,
            size: cards.len() as u8,
        }
    }

    fn draw(&mut self) -> Option<CardId> {
        if self.is_empty() {
            return None;
        }

        let card = self.peek();
        self.top += 1;
        card
    }

    fn peek(&self) -> Option<CardId> {
        if self.is_empty() {
            return None;
        }
        Some(self.cards[self.top as usize])
    }

    fn is_empty(&self) -> bool {
        self.top >= self.size
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decks([Deck; NUMBER_OF_LEVELS]);

impl Decks {
    pub fn new(by_level: [&[CardId]; NUMBER_OF_LEVELS]) -> Decks {
        Decks([
            Deck::new(by_level[0]),
            Deck::new(by_level[1]),
            Deck::new(by_level[2]),
        ])
    }

    pub fn draw(&mut self, level: Level) -> Option<CardId> {
        self.0[level.index()].draw()
    }

    pub fn peek(&self, level: Level) -> Option<CardId> {
        self.0[level.index()].peek()
    }

    pub fn is_empty(&self, level: Level) -> bool {
        self.0[level.index()].is_empty()
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    fn sample_deck() -> Deck {
        Deck::new(&[
            CardId::new(0).unwrap(),
            CardId::new(1).unwrap(),
            CardId::new(2).unwrap(),
            CardId::new(3).unwrap(),
            CardId::new(4).unwrap(),
            CardId::new(5).unwrap(),
            CardId::new(6).unwrap(),
            CardId::new(7).unwrap(),
            CardId::new(8).unwrap(),
        ])
    }

    #[test]
    fn draw_is_ok() {
        let mut deck = sample_deck();
        for i in 0..9 {
            assert!(!deck.is_empty());
            assert_eq!(deck.draw(), CardId::new(i))
        }
        assert!(deck.is_empty());
        assert_eq!(deck.draw(), None);
    }

    #[test]
    fn peek_dont_consume() {
        let deck = sample_deck();
        assert_eq!(deck.peek(), deck.peek());
    }

    #[test]
    fn draw_in_a_level() {
        let deck1 = &[
            CardId::new(0).unwrap(),
            CardId::new(1).unwrap(),
            CardId::new(2).unwrap(),
        ];
        let deck2 = &[
            CardId::new(7).unwrap(),
            CardId::new(8).unwrap(),
            CardId::new(9).unwrap(),
        ];
        let deck3 = &[CardId::new(4).unwrap(), CardId::new(5).unwrap()];
        assert_eq!(
            Decks::new([deck1, deck2, deck3]).draw(Level::Three),
            CardId::new(4)
        );
    }

    #[test]
    fn size_of_deck_is_126() {
        assert_eq!(std::mem::size_of::<Decks>(), 126);
    }
}
