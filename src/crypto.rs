use crate::field::{AdditiveShare, Block};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Seed(pub [u8; 32]);

impl Seed {
    pub fn from_u64(value: u64) -> Self {
        let mut bytes = [0u8; 32];
        bytes[..8].copy_from_slice(&value.to_le_bytes());
        bytes[8..16].copy_from_slice(&value.rotate_left(17).to_le_bytes());
        bytes[16..24].copy_from_slice(&(!value).to_le_bytes());
        bytes[24..32].copy_from_slice(&value.wrapping_mul(0x9e37_79b9_7f4a_7c15).to_le_bytes());
        Self(bytes)
    }
}

#[derive(Clone)]
pub struct ChaCha20 {
    key: [u32; 8],
    nonce: [u32; 3],
    counter: u32,
    buffer: [u8; 64],
    offset: usize,
}

impl ChaCha20 {
    pub fn new(seed: Seed, nonce: u64) -> Self {
        let mut key = [0u32; 8];
        for (i, chunk) in seed.0.chunks_exact(4).enumerate() {
            key[i] = u32::from_le_bytes(chunk.try_into().expect("chunk length"));
        }
        let nonce = [nonce as u32, (nonce >> 32) as u32, 0x4542_4444];
        Self {
            key,
            nonce,
            counter: 0,
            buffer: [0u8; 64],
            offset: 64,
        }
    }

    pub fn fill_bytes(&mut self, out: &mut [u8]) {
        for byte in out.iter_mut() {
            if self.offset == 64 {
                self.buffer = self.block();
                self.offset = 0;
                self.counter = self.counter.wrapping_add(1);
            }
            *byte = self.buffer[self.offset];
            self.offset += 1;
        }
    }

    pub fn next_block(&mut self) -> Block {
        let mut bytes = [0u8; 16];
        self.fill_bytes(&mut bytes);
        Block::from_bytes(bytes)
    }

    fn block(&self) -> [u8; 64] {
        let constants = [
            0x6170_7865u32,
            0x3320_646eu32,
            0x7962_2d32u32,
            0x6b20_6574u32,
        ];
        let mut state = [
            constants[0],
            constants[1],
            constants[2],
            constants[3],
            self.key[0],
            self.key[1],
            self.key[2],
            self.key[3],
            self.key[4],
            self.key[5],
            self.key[6],
            self.key[7],
            self.counter,
            self.nonce[0],
            self.nonce[1],
            self.nonce[2],
        ];
        let original = state;
        for _ in 0..10 {
            quarter_round(&mut state, 0, 4, 8, 12);
            quarter_round(&mut state, 1, 5, 9, 13);
            quarter_round(&mut state, 2, 6, 10, 14);
            quarter_round(&mut state, 3, 7, 11, 15);
            quarter_round(&mut state, 0, 5, 10, 15);
            quarter_round(&mut state, 1, 6, 11, 12);
            quarter_round(&mut state, 2, 7, 8, 13);
            quarter_round(&mut state, 3, 4, 9, 14);
        }
        for (s, o) in state.iter_mut().zip(original) {
            *s = s.wrapping_add(o);
        }
        let mut out = [0u8; 64];
        for (chunk, word) in out.chunks_exact_mut(4).zip(state) {
            chunk.copy_from_slice(&word.to_le_bytes());
        }
        out
    }
}

fn quarter_round(state: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    state[a] = state[a].wrapping_add(state[b]);
    state[d] ^= state[a];
    state[d] = state[d].rotate_left(16);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] ^= state[c];
    state[b] = state[b].rotate_left(12);
    state[a] = state[a].wrapping_add(state[b]);
    state[d] ^= state[a];
    state[d] = state[d].rotate_left(8);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] ^= state[c];
    state[b] = state[b].rotate_left(7);
}

pub fn prf_block(seed: Seed, domain: u64, label: u64) -> Block {
    let mut rng = ChaCha20::new(seed, domain ^ label.rotate_left(13));
    rng.next_block()
}

pub fn prf_u64(seed: Seed, domain: u64, label: u64) -> u64 {
    prf_block(seed, domain, label).0 as u64
}

pub fn share_block(value: Block, seed: Seed, domain: u64) -> AdditiveShare {
    let mut rng = ChaCha20::new(seed, domain);
    let left = rng.next_block();
    AdditiveShare {
        left,
        right: value - left,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chacha_is_deterministic() {
        let seed = Seed::from_u64(7);
        assert_eq!(prf_block(seed, 1, 9), prf_block(seed, 1, 9));
        assert_ne!(prf_block(seed, 1, 9), prf_block(seed, 1, 10));
    }

    #[test]
    fn additive_share_reconstructs() {
        let value = Block(123456789);
        let share = share_block(value, Seed::from_u64(3), 99);
        assert_eq!(share.reconstruct(), value);
    }
}
