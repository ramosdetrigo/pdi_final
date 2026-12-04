use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

pub mod node;
use node::*;

const TABLE_GROUP_SIZE: usize = 18; // u128 + u8 + u8
pub struct InverseHuffTable {
    /// indexed by byte value: (code, bit length); None = symbol never occurred
    pub codes: HashMap<(u128, u8), u8>,
}

impl InverseHuffTable {
    #[must_use]
    pub fn decode(&self, encoded: &[u8], remainder: u8) -> Vec<u8> {
        if encoded.is_empty() {
            return Vec::new();
        }

        // Total number of *valid* bits in the stream.
        // If remainder == 8, the last byte was full (no partial byte was pushed).
        // Otherwise the last byte contains 8 - remainder valid bits.
        let total_bits: usize = if remainder == 8 {
            encoded.len() * 8
        } else {
            (encoded.len() - 1) * 8 + (8 - remainder) as usize
        };

        let mut output = Vec::new();
        let mut code: u128 = 0;
        let mut code_len: u8 = 0;

        for i in 0..total_bits {
            let byte = encoded[i / 8];
            let bit = (byte >> (7 - (i % 8))) & 1;

            code = (code << 1) | (bit as u128);
            code_len += 1;

            if let Some(&sym) = self.codes.get(&(code, code_len)) {
                output.push(sym);
                code = 0;
                code_len = 0;
            }
        }

        assert_eq!(code_len, 0, "bitstream ended mid-code");
        output
    }

    #[must_use]
    pub fn serialize(&self) -> Vec<u8> {
        let mut result = Vec::new();

        for (&(code, bit_len), &symbol) in &self.codes {
            result.extend_from_slice(&code.to_be_bytes());
            result.push(bit_len);
            result.push(symbol);
        }

        result
    }

    pub fn deserialize(data: &[u8]) -> Self {
        assert_eq!(data.len() % TABLE_GROUP_SIZE, 0, "corrupted ihuff table");

        let mut codes = HashMap::new();

        for chunk in data.chunks_exact(TABLE_GROUP_SIZE) {
            let code = u128::from_be_bytes(chunk[0..16].try_into().unwrap());

            let bit_len = chunk[16];
            let symbol = chunk[17];

            codes.insert((code, bit_len), symbol);
        }

        Self { codes }
    }
}

pub struct HuffTable {
    /// indexed by byte value: (code, bit length); None = symbol never occurred
    pub codes: [Option<(u128, u8)>; 256],
}

impl HuffTable {
    #[must_use]
    pub fn new(root: PNode<u8>) -> Self {
        if root.is_leaf() {
            let mut codes = [None; 256];
            codes[root.value as usize] = Some((0, 1));
            return Self { codes };
        }

        let rootptr = root.ptr();
        let mut codes = [None; 256];
        let mut stack = vec![(rootptr, 0u128, 0u8)];

        while let Some((ptr, code, len)) = stack.pop() {
            let node = unsafe { ptr.as_ref() };
            if node.is_leaf() {
                codes[node.value as usize] = Some((code, len));
            } else {
                if let Some(r) = node.right {
                    stack.push((r, (code << 1) | 1, len + 1));
                }
                if let Some(l) = node.left {
                    stack.push((l, code << 1, len + 1));
                }
            }
        }

        unsafe { drop(Box::from_raw(rootptr.as_ptr())) };
        Self { codes }
    }

    #[allow(dead_code)]
    pub fn print(&self) {
        self.codes
            .into_iter()
            .enumerate()
            .for_each(|(value, c)| match c {
                Some((code, len)) => {
                    println!("{value}: {:0width$b}", code, width = len as usize);
                }
                None => println!("{value}: X"),
            });
    }

    #[must_use]
    pub fn encode(&self, og_data: &[u8]) -> (Vec<u8>, u8) {
        let mut output: Vec<u8> = Vec::new();

        let mut buffer = 0u8;
        let mut remainder = 8u8;
        for value in og_data {
            let (mut code, mut code_len) = self.codes[*value as usize].unwrap();
            while code_len > 0 {
                // It fits, write directly
                if remainder >= code_len {
                    let step = remainder - code_len;
                    let block = code << step;
                    buffer |= block as u8;
                    remainder -= code_len;
                    code_len = 0;
                // No fit, write as much as possible
                } else {
                    let step = code_len - remainder;
                    let block = code >> step;
                    buffer |= block as u8;
                    code_len -= remainder;
                    remainder = 0;
                    code = code & ((1 << step) - 1) // reduce code to what's left
                }

                // Flush buffer if remainder = 0
                if remainder == 0 {
                    output.push(buffer);
                    buffer = 0;
                    remainder = 8;
                }
            }
        }

        // Flush final buffer if remainder < 8
        if remainder < 8 {
            output.push(buffer);
        }

        (output, remainder)
    }

    #[must_use]
    pub fn inverse(&self) -> InverseHuffTable {
        let mut codes: HashMap<(u128, u8), u8> = HashMap::new();
        for (sym, entry) in self.codes.iter().enumerate() {
            if let Some((code, len)) = entry {
                codes.insert((*code, *len), sym as u8);
            }
        }
        InverseHuffTable { codes }
    }

    #[must_use]
    pub fn from_data(data: &[u8]) -> Self {
        assert!(
            data.len() > 0,
            "Invalid image data. Data size should be greater than 0."
        );

        let mut pqueue: BinaryHeap<Reverse<(Key, PNodePtr<u8>)>> = calc_counts(data)
            .into_iter()
            .enumerate()
            .filter(|(_, count)| *count > 0)
            .map(|(v, count)| Reverse((Key::new(count, 0, v as u8), PNode::new(v as u8).ptr())))
            .collect();

        while pqueue.len() > 1 {
            let Reverse((k1, p1)) = pqueue.pop().unwrap();
            let Reverse((k2, p2)) = pqueue.pop().unwrap();

            let new_k = Key::new(k1.weight + k2.weight, k1.height.max(k2.height) + 1, 255);
            let mut new_p = PNode::new(0u8);
            new_p.left = Some(p1);
            new_p.right = Some(p2);

            pqueue.push(Reverse((new_k, new_p.ptr())));
        }

        let Reverse((_, root)) = pqueue.pop().unwrap();
        let root = *unsafe { Box::from_raw(root.as_ptr()) };
        Self::new(root)
    }
}

#[must_use]
pub fn calc_counts(data: &[u8]) -> [u64; 256] {
    let mut counts: [u64; 256] = [0; 256];
    data.iter().for_each(|p| counts[*p as usize] += 1);
    counts
}
