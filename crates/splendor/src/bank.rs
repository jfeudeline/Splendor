use crate::gem::Gem;
use crate::player_count::PlayerCount;
use crate::token::Token;
use crate::token_counts::TokenCounts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bank {
    tokens: TokenCounts,
}

impl Bank {
    pub fn new(player_count: PlayerCount) -> Bank {
        let n_gems = match player_count {
            PlayerCount::Two => 4u8,
            PlayerCount::Three => 5u8,
            PlayerCount::Four => 7u8,
        };
        let mut tokens: TokenCounts = Default::default();
        for gem in Gem::ALL {
            tokens.set(Token::Gem(gem), n_gems);
        }
        tokens.set(Token::Gold, 5);
        Bank { tokens }
    }

    pub fn get(&self, token: Token) -> u8 {
        self.tokens.get(token)
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn get_gives_number_of_tokens() {
        let tokens = TokenCounts::new([5, 4, 3, 2, 1, 0]);
        let bank = Bank { tokens };
        for token in Token::ALL {
            assert_eq!(bank.get(token), tokens.get(token));
        }
    }

    #[test]
    fn right_total_of_tokens() {
        for player_count in [PlayerCount::Two, PlayerCount::Three, PlayerCount::Four] {
            let bank = Bank::new(player_count);
            match player_count {
                PlayerCount::Two => assert_eq!(bank.tokens.total(), 25),
                PlayerCount::Three => assert_eq!(bank.tokens.total(), 30),
                PlayerCount::Four => assert_eq!(bank.tokens.total(), 40),
            }
        }
    }
}
