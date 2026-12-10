use crate::player_id::{MAX_PLAYERS, PlayerId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlayerSet(u16);

impl PlayerSet {
    pub fn new() -> PlayerSet {
        PlayerSet(0u16)
    }

    pub fn insert(&mut self, id: PlayerId) {
        self.0 |= 1u16 << id.index();
    }

    pub fn remove(&mut self, id: PlayerId) {
        self.0 &= !(1u16 << id.index());
    }

    pub fn contains(&self, id: PlayerId) -> bool {
        self.0 & (1u16 << id.index()) != 0u16
    }

    pub fn iter(&self) -> impl Iterator<Item = PlayerId> {
        (0..MAX_PLAYERS as usize)
            .filter(move |i| (self.0 & (1u16 << i)) != 0u16)
            .map(PlayerId::from_index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_a_player_is_ok() {
        let mut players = PlayerSet::new();
        players.insert(PlayerId::from_index(3));
        assert_eq!(players, PlayerSet(1u16 << 3));
    }

    #[test]
    fn contains_is_ok() {
        let mut players = PlayerSet::new();
        let player = PlayerId::from_index(3);
        players.insert(player);
        assert!(players.contains(player));
        assert!(!players.contains(PlayerId::from_index(4)))
    }

    #[test]
    fn remove_a_player_is_ok() {
        let mut players = PlayerSet(1u16 << 7);
        players.remove(PlayerId::from_index(7));
        assert_eq!(players, PlayerSet(0u16));
    }

    #[test]
    fn insert_two_players_is_ok() {
        let mut players = PlayerSet::new();
        players.insert(PlayerId::from_index(3));
        players.insert(PlayerId::from_index(7));
        assert_eq!(players, PlayerSet((1u16 << 3) | (1u16 << 7)));
    }

    #[test]
    fn insert_same_player_is_ok() {
        let mut players = PlayerSet::new();
        players.insert(PlayerId::from_index(3));
        players.insert(PlayerId::from_index(3));
        assert_eq!(players, PlayerSet(1u16 << 3));
    }

    #[test]
    fn insert_remove_roundtrips() {
        let mut players = PlayerSet::new();
        players.insert(PlayerId::from_index(3));
        players.remove(PlayerId::from_index(3));
        assert_eq!(players, PlayerSet(0u16));
    }

    #[test]
    fn iterate_on_player_set() {
        let mut players = PlayerSet::new();
        players.insert(PlayerId::from_index(3));
        players.insert(PlayerId::from_index(7));
        let mut iter = players.iter();
        assert_eq!(iter.next(), Some(PlayerId::from_index(3)));
        assert_eq!(iter.next(), Some(PlayerId::from_index(7)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn iterate_on_empty_set_returns_none() {
        let players = PlayerSet::new();
        let mut iter = players.iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn iterating_keeps_the_set_intact() {
        let mut players = PlayerSet::new();
        let three = PlayerId::from_index(3);
        let seven = PlayerId::from_index(7);
        players.insert(three);
        players.insert(seven);

        let first: Vec<PlayerId> = players.iter().collect();
        assert_eq!(first.len(), 2);

        assert!(players.contains(three));
        assert!(players.contains(seven));

        let second: Vec<PlayerId> = players.iter().collect();
        assert_eq!(first, second);
    }

    #[test]
    fn player_set_is_two_byte() {
        assert_eq!(std::mem::size_of::<PlayerSet>(), 2);
    }
}
