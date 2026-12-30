use crate::player_id::MAX_PLAYERS;
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    ranks: [u8; MAX_PLAYERS as usize],
    players: u8,
}

impl Outcome {
    pub fn new(ranks: &[u8]) -> Option<Self> {
        if (ranks.len() > MAX_PLAYERS as usize) || ranks.is_empty() {
            return None;
        }

        let mut res = [0u8; MAX_PLAYERS as usize];
        res[..ranks.len()].copy_from_slice(ranks);

        Some(Outcome {
            ranks: res,
            players: ranks.len() as u8,
        })
    }

    pub fn ranks(&self) -> &[u8] {
        &self.ranks[..self.players as usize]
    }
}

impl Serialize for Outcome {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("Outcome", 1)?;
        state.serialize_field("ranks", self.ranks())?;
        state.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_new_roundtrip() {
        assert_eq!(Outcome::new(&[1]).unwrap().ranks(), &[1]);
        assert_eq!(Outcome::new(&[1, 2]).unwrap().ranks(), &[1, 2]);
        assert_eq!(Outcome::new(&[1, 2, 3, 4]).unwrap().ranks(), &[1, 2, 3, 4]);
        assert_eq!(Outcome::new(&[1; 10]).unwrap().ranks(), &[1; 10]);
        assert!(Outcome::new(&[1; 11]).is_none());
        assert!(Outcome::new(&[1; u8::MAX as usize]).is_none());
        assert!(Outcome::new(&[]).is_none());
    }

    #[test]
    fn outcome_is_eleven_bytes() {
        assert_eq!(size_of::<Outcome>(), 11);
    }

    #[test]
    fn serialize_two_players() {
        assert_eq!(
            serde_json::to_string(&Outcome::new(&[1, 2]).unwrap()).unwrap(),
            r#"{"ranks":[1,2]}"#
        );
    }

    #[test]
    fn serialize_ten_players() {
        assert_eq!(
            serde_json::to_string(&Outcome::new(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]).unwrap())
                .unwrap(),
            r#"{"ranks":[1,2,3,4,5,6,7,8,9,10]}"#
        );
    }

    #[test]
    fn serialize_single_player() {
        assert_eq!(
            serde_json::to_string(&Outcome::new(&[1]).unwrap()).unwrap(),
            r#"{"ranks":[1]}"#
        );
    }
}
