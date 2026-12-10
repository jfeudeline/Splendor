use std::fmt;

pub const MAX_PLAYERS: u8 = 10;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InvalidPlayerId(u8);

impl fmt::Display for InvalidPlayerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid player ID: {} (expected {} or less)",
            self.0,
            MAX_PLAYERS - 1
        )
    }
}

impl std::error::Error for InvalidPlayerId {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlayerId(u8);

impl TryFrom<u8> for PlayerId {
    type Error = InvalidPlayerId;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if value >= MAX_PLAYERS {
            return Err(InvalidPlayerId(value));
        }
        Ok(PlayerId(value))
    }
}

impl PlayerId {
    pub(crate) fn from_index(index: usize) -> PlayerId {
        debug_assert!(index < MAX_PLAYERS as usize);
        PlayerId(index as u8)
    }

    pub fn index(self) -> usize {
        self.0 as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_less_than_max_players_are_valid() {
        assert_eq!(PlayerId::try_from(0), Ok(PlayerId(0u8)));
        assert_eq!(
            PlayerId::try_from(MAX_PLAYERS - 1),
            Ok(PlayerId(MAX_PLAYERS - 1))
        );
    }

    #[test]
    fn id_more_than_max_players_are_non_valid() {
        assert_eq!(PlayerId::try_from(u8::MAX), Err(InvalidPlayerId(u8::MAX)));
        assert_eq!(
            PlayerId::try_from(MAX_PLAYERS),
            Err(InvalidPlayerId(MAX_PLAYERS))
        );
    }

    #[test]
    fn displays_error_message() {
        assert!(InvalidPlayerId(0).to_string().contains("0 (expected"));
    }

    #[test]
    fn index_roundtrips() {
        for i in 0..MAX_PLAYERS {
            let id = PlayerId(i);
            assert_eq!(PlayerId::try_from(id.index() as u8), Ok(id))
        }
    }

    #[test]
    fn player_id_is_one_byte() {
        assert_eq!(std::mem::size_of::<PlayerId>(), 1);
    }
}
