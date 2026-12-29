use crate::{card::CardId, gem_counts::GemCounts, token_counts::TokenCounts};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReservedCard {
    card_id: CardId,
    hidden: bool,
}

impl ReservedCard {
    pub fn new(card_id: CardId, hidden: bool) -> ReservedCard {
        ReservedCard { card_id, hidden }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Player {
    tokens: TokenCounts,
    bonuses: GemCounts,
    points: u8,
    cards_bought: u8,
    reserved: [Option<ReservedCard>; 3],
    n_reserved: u8,
}

impl Player {
    pub fn reserve_card(&mut self, card_id: CardId, hidden: bool) -> bool {
        for i in 0..3 {
            if self.reserved[i].is_none() {
                self.reserved[i] = Some(ReservedCard::new(card_id, hidden));
                self.n_reserved += 1;
                return true;
            }
        }
        false
    }

    // Accesseurs utilisés par les tests et prévus pour la phase 2.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn cards_bought(self) -> u8 {
        self.cards_bought
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn points(self) -> u8 {
        self.points
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn tokens(self) -> TokenCounts {
        self.tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gem::Gem;
    use crate::token::Token;

    #[test]
    fn default_is_zero() {
        let player = Player::default();
        for gem in Gem::ALL {
            assert_eq!(player.bonuses.get(gem), 0);
        }
        for token in Token::ALL {
            assert_eq!(player.tokens().get(token), 0);
        }
        assert_eq!(player.points(), 0u8);
        assert_eq!(player.cards_bought(), 0u8);
        assert_eq!(player.reserved, [None; 3]);
        assert_eq!(player.n_reserved, 0);
    }

    #[test]
    fn add_reserved_card_is_ok() {
        let mut player = Player::default();
        player.reserve_card(CardId::new(0).unwrap(), true);
        assert_eq!(
            player.reserved[0],
            Some(ReservedCard::new(CardId::new(0).unwrap(), true))
        );
        assert_eq!(player.n_reserved, 1);

        player.reserve_card(CardId::new(1).unwrap(), true);
        assert_eq!(
            player.reserved[0],
            Some(ReservedCard::new(CardId::new(0).unwrap(), true))
        );
        assert_eq!(
            player.reserved[1],
            Some(ReservedCard::new(CardId::new(1).unwrap(), true))
        );
        assert_eq!(player.n_reserved, 2);

        player.reserve_card(CardId::new(2).unwrap(), true);
        assert_eq!(
            player.reserved[0],
            Some(ReservedCard::new(CardId::new(0).unwrap(), true))
        );
        assert_eq!(
            player.reserved[1],
            Some(ReservedCard::new(CardId::new(1).unwrap(), true))
        );
        assert_eq!(
            player.reserved[2],
            Some(ReservedCard::new(CardId::new(2).unwrap(), true))
        );
        assert_eq!(player.n_reserved, 3);

        player.reserve_card(CardId::new(3).unwrap(), true);
        assert_eq!(
            player.reserved[0],
            Some(ReservedCard::new(CardId::new(0).unwrap(), true))
        );
        assert_eq!(
            player.reserved[1],
            Some(ReservedCard::new(CardId::new(1).unwrap(), true))
        );
        assert_eq!(
            player.reserved[2],
            Some(ReservedCard::new(CardId::new(2).unwrap(), true))
        );
        assert_eq!(player.n_reserved, 3);
        assert!(!player.reserve_card(CardId::new(3).unwrap(), true))
    }

    #[test]
    fn player_is_twenty_bytes() {
        assert_eq!(size_of::<Player>(), 20);
    }
}
