use crate::crypto::{prf_u64, Seed};
use crate::field::Block;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LabelValue {
    pub label: u64,
    pub value: Block,
}

#[derive(Clone, Debug)]
pub struct EbdMessage {
    pub seed: Seed,
    pub slots: Vec<Option<LabelValue>>,
}

impl EbdMessage {
    pub fn encode(items: &[LabelValue], w: usize, seed: Seed) -> Result<Self, String> {
        let size = (items.len().max(w + 1) * 2).next_power_of_two();
        let mut slots: Vec<Option<LabelValue>> = vec![None; size];
        for item in items {
            let mut placed = false;
            for probe in 0..w.max(1) {
                let h = prf_u64(seed, probe as u64, item.label) as usize % size;
                if slots[h].is_none() {
                    slots[h] = Some(item.clone());
                    placed = true;
                    break;
                }
            }
            if !placed {
                return Err(format!("EBD encoding failed for label {}", item.label));
            }
        }
        Ok(Self { seed, slots })
    }

    pub fn decode(&self, label: u64, w: usize) -> Option<Block> {
        for probe in 0..w.max(1) {
            let h = prf_u64(self.seed, probe as u64, label) as usize % self.slots.len();
            if let Some(item) = &self.slots[h] {
                if item.label == label {
                    return Some(item.value);
                }
            }
        }
        None
    }

    pub fn serialized_len(&self) -> usize {
        let seed_len = 32;
        let slot_tag_len = self.slots.len();
        let occupied = self.slots.iter().filter(|slot| slot.is_some()).count();
        seed_len + slot_tag_len + occupied * (8 + Block::BYTES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ebd_round_trips_sparse_values() {
        let items = vec![
            LabelValue { label: 7, value: Block(11) },
            LabelValue { label: 9, value: Block(13) },
        ];
        let msg = EbdMessage::encode(&items, 16, Seed::from_u64(1)).unwrap();
        assert_eq!(msg.decode(7, 16), Some(Block(11)));
        assert_eq!(msg.decode(9, 16), Some(Block(13)));
        assert_eq!(msg.decode(10, 16), None);
    }
}
