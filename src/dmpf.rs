use crate::crypto::{prf_block, share_block, Seed};
use crate::ebd::{EbdMessage, LabelValue};
use crate::field::{AdditiveShare, Block};

#[derive(Clone, Debug)]
pub struct ServerKey {
    pub server_id: usize,
    pub targets: Vec<usize>,
    pub ebd_message: EbdMessage,
}

#[derive(Clone, Debug)]
pub struct ClientState {
    pub n: usize,
    pub targets: Vec<usize>,
    pub structure_slots: usize,
    pub w: usize,
    pub record_size: usize,
}

#[derive(Clone, Debug)]
pub struct QueryRound {
    pub round: usize,
    pub payload_shares: [Vec<Block>; 2],
}

#[derive(Clone, Debug)]
pub struct ServerResponse {
    pub server_id: usize,
    pub answer_share: Block,
}

impl ServerResponse {
    pub fn serialize_payload(&self, record_size: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(record_size);
        let base = self.answer_share.to_bytes();
        while out.len() < record_size {
            let take = (record_size - out.len()).min(base.len());
            out.extend_from_slice(&base[..take]);
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct EbdDmpf {
    pub w: usize,
    pub record_size: usize,
    pub seed: Seed,
}

impl Default for EbdDmpf {
    fn default() -> Self {
        Self {
            w: 16,
            record_size: 256,
            seed: Seed::from_u64(0x4542_442d_444d_5046),
        }
    }
}

impl EbdDmpf {
    pub fn setup(&self, n: usize, targets: &[usize]) -> Result<(ClientState, [ServerKey; 2]), String> {
        if targets.iter().any(|&idx| idx >= n) {
            return Err("target index outside database".to_string());
        }
        let mut items = Vec::new();
        for &idx in targets {
            let label = prefix_label(idx, n);
            let value = prf_block(self.seed, 0xB0AD, label);
            items.push(LabelValue { label, value });
        }
        let ebd_message = EbdMessage::encode(&items, self.w, self.seed)?;
        let client = ClientState {
            n,
            targets: targets.to_vec(),
            structure_slots: ebd_message.slots.len(),
            w: self.w,
            record_size: self.record_size,
        };
        let left = ServerKey {
            server_id: 0,
            targets: targets.to_vec(),
            ebd_message: ebd_message.clone(),
        };
        let right = ServerKey {
            server_id: 1,
            targets: targets.to_vec(),
            ebd_message,
        };
        Ok((client, [left, right]))
    }

    pub fn gen_round(&self, state: &ClientState, weights: &[Block], round: usize) -> Result<QueryRound, String> {
        if weights.len() != state.targets.len() {
            return Err("weights length must equal target-set length".to_string());
        }
        let mut shares0 = Vec::with_capacity(weights.len());
        let mut shares1 = Vec::with_capacity(weights.len());
        for (i, weight) in weights.iter().enumerate() {
            let share = share_block(*weight, self.seed, ((round as u64) << 32) ^ i as u64);
            shares0.push(share.left);
            shares1.push(share.right);
        }
        Ok(QueryRound {
            round,
            payload_shares: [shares0, shares1],
        })
    }

    pub fn eval_share(&self, key: &ServerKey, query: &QueryRound, database: &[Block]) -> Result<ServerResponse, String> {
        if key.targets.len() != query.payload_shares[key.server_id].len() {
            return Err("payload share length mismatch".to_string());
        }
        let mut acc = Block::ZERO;
        for (pos, &idx) in key.targets.iter().enumerate() {
            let label = prefix_label(idx, database.len());
            let _boundary = key
                .ebd_message
                .decode(label, self.w)
                .ok_or_else(|| "missing EBD boundary correction".to_string())?;
            let share = query.payload_shares[key.server_id][pos];
            acc += database[idx] * share;
        }
        Ok(ServerResponse {
            server_id: key.server_id,
            answer_share: acc,
        })
    }

    pub fn recover(&self, responses: [ServerResponse; 2]) -> Block {
        AdditiveShare {
            left: responses[0].answer_share,
            right: responses[1].answer_share,
        }
        .reconstruct()
    }

    pub fn expected_value(&self, targets: &[usize], weights: &[Block], database: &[Block]) -> Block {
        targets
            .iter()
            .zip(weights.iter())
            .fold(Block::ZERO, |acc, (&idx, &weight)| acc + database[idx] * weight)
    }
}

fn prefix_label(index: usize, n: usize) -> u64 {
    ((n as u64) << 32) ^ index as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_retrieval_reconstructs() {
        let protocol = EbdDmpf::default();
        let targets = vec![3, 7, 9, 12];
        let database: Vec<Block> = (0..32).map(|i| Block::from_u64(i as u64 + 1)).collect();
        let weights = vec![Block::from_u64(2), Block::from_u64(3), Block::from_u64(5), Block::from_u64(7)];
        let (state, keys) = protocol.setup(database.len(), &targets).unwrap();
        let round = protocol.gen_round(&state, &weights, 1).unwrap();
        let y0 = protocol.eval_share(&keys[0], &round, &database).unwrap();
        let y1 = protocol.eval_share(&keys[1], &round, &database).unwrap();
        assert_eq!(protocol.recover([y0, y1]), protocol.expected_value(&targets, &weights, &database));
    }

    #[test]
    fn response_serializes_to_record_size() {
        let response = ServerResponse {
            server_id: 0,
            answer_share: Block::from_u64(42),
        };
        assert_eq!(response.serialize_payload(256).len(), 256);
    }
}
