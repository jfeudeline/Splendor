use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Hash)]
#[serde(transparent)]
pub struct DecisionId(u32);

impl DecisionId {
    pub fn new(value: u32) -> Self {
        DecisionId(value)
    }

    pub fn value(self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_value_roundtrip() {
        for i in [0u32, 5, 99, 999999, u32::MAX] {
            assert_eq!(DecisionId::new(i).value(), i)
        }
    }

    #[test]
    fn decision_id_is_four_bytes() {
        assert_eq!(size_of::<DecisionId>(), 4);
    }
}
