use crate::{
    bank::Bank, card::CardId, config::Config, decks::Decks, market::Market, noble::NobleId,
    player::Player,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    config: Config,
    players: [Player; 4],
    bank: Bank,
    market: Market,
    decks: Decks,
    nobles: [Option<NobleId>; 5],
}

impl State {
    pub fn new(config: Config, decks: [&[CardId]; 3], nobles: &[NobleId], market: Market) -> State {
        State {
            config,
            players: [Player::default(); 4],
            bank: Bank::new(config),
            market,
            decks: Decks::new(decks),
            nobles: [
                nobles.first().copied(),
                nobles.get(1).copied(),
                nobles.get(2).copied(),
                nobles.get(3).copied(),
                nobles.get(4).copied(),
            ],
        }
    }

    pub(crate) fn market(&mut self) -> &mut Market {
        &mut self.market
    }

    pub(crate) fn decks(&mut self) -> &mut Decks {
        &mut self.decks
    }
}

#[cfg(test)]
mod tests {
    use crate::gem::Gem;
    use crate::level::Level;
    use crate::market::Slot;
    use crate::token::Token;

    use super::*;

    fn sample_state() -> State {
        let deck1: &[CardId] = &[
            CardId::new(0).unwrap(),
            CardId::new(1).unwrap(),
            CardId::new(2).unwrap(),
            CardId::new(3).unwrap(),
        ];
        let deck2: &[CardId] = &[
            CardId::new(7).unwrap(),
            CardId::new(8).unwrap(),
            CardId::new(9).unwrap(),
        ];
        let deck3: &[CardId] = &[CardId::new(4).unwrap(), CardId::new(5).unwrap()];
        let decks = [deck1, deck2, deck3];

        let nobles = &[
            NobleId::new(0).unwrap(),
            NobleId::new(1).unwrap(),
            NobleId::new(2).unwrap(),
            NobleId::new(4).unwrap(),
            NobleId::new(5).unwrap(),
        ];

        State::new(
            Config {
                players: crate::player_count::PlayerCount::Four,
            },
            decks,
            nobles,
            Market::default(),
        )
    }

    #[test]
    fn new_state_is_ok() {
        let state = sample_state();

        assert_eq!(state.config.players, crate::player_count::PlayerCount::Four);

        // Les joueurs sont tous à zéro (Player::default).
        for player in &state.players {
            assert_eq!(player.points(), 0);
            assert_eq!(player.cards_bought(), 0);
            assert_eq!(player.tokens().total(), 0);
        }

        // La banque : 7 jetons par couleur + 5 or pour 4 joueurs.
        for gem in Gem::ALL {
            assert_eq!(state.bank.get(Token::Gem(gem)), 7);
        }
        assert_eq!(state.bank.get(Token::Gold), 5);

        // Le marché est vide par défaut.
        for level in Level::ALL {
            for slot in 0..4 {
                assert_eq!(
                    state
                        .market
                        .get_at(level, Slot::new(slot).expect("Slot invalide")),
                    None
                );
            }
        }

        // Les decks sont remplis dans l'ordre fourni.
        assert_eq!(state.decks.peek(Level::One), CardId::new(0));
        assert_eq!(state.decks.peek(Level::Two), CardId::new(7));
        assert_eq!(state.decks.peek(Level::Three), CardId::new(4));

        // Les nobles sont posés dans l'ordre fourni.
        assert_eq!(state.nobles[0], NobleId::new(0));
        assert_eq!(state.nobles[1], NobleId::new(1));
        assert_eq!(state.nobles[4], NobleId::new(5));
    }

    #[test]
    fn missing_nobles_become_none() {
        let deck1: &[CardId] = &[];
        let deck2: &[CardId] = &[];
        let deck3: &[CardId] = &[];
        let decks = [deck1, deck2, deck3];

        // On fournit moins de nobles que la capacité (3 sur 5).
        let nobles = &[
            NobleId::new(0).unwrap(),
            NobleId::new(1).unwrap(),
            NobleId::new(2).unwrap(),
        ];

        let state = State::new(
            Config {
                players: crate::player_count::PlayerCount::Four,
            },
            decks,
            nobles,
            Market::default(),
        );

        assert_eq!(state.nobles[0], NobleId::new(0));
        assert_eq!(state.nobles[2], NobleId::new(2));
        assert_eq!(state.nobles[3], None);
        assert_eq!(state.nobles[4], None);
    }

    #[test]
    fn size_of_state_is_247() {
        assert_eq!(std::mem::size_of::<State>(), 247);
    }
}
