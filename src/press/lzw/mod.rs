use std::{array, collections::HashMap};

use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

pub struct LZW();

impl LZW {
    pub fn new() -> Self {
        Self()
    }

    pub fn encode(&mut self, og_data: &[u8]) -> Vec<u16> {
        let mut dict: HashMap<Vec<u8>, u16> = (0u16..=255).map(|i| (vec![i as u8], i)).collect();
        let mut next_code: u16 = 256;
        let mut output = Vec::new();
        let mut crs = Vec::new(); // Currently recognized sequence

        for value in og_data {
            let mut new_crs = crs.clone();
            new_crs.push(*value);
            if dict.contains_key(&new_crs) {
                crs = new_crs;
            } else {
                output.push(*dict.get(&crs).unwrap());
                if next_code < u16::MAX {
                    dict.insert(new_crs, next_code);
                    next_code += 1;
                }
                crs = vec![*value];
            }
        }
        if !crs.is_empty() {
            output.push(*dict.get(&crs).unwrap());
        }
        output
    }

    pub fn decode(&mut self, encoded_image: &[u16]) -> Option<Vec<u8>> {
        if encoded_image.is_empty() {
            return Some(Vec::new());
        }

        let mut dict: Vec<Vec<u8>> = (0..=255).map(|code| vec![code as u8]).collect();
        let mut next_code = 256u16;
        let mut output: Vec<u8> = Vec::new();

        let first_code = *encoded_image.first()? as usize;
        let mut previous = dict.get(first_code)?.clone();
        output.extend_from_slice(&previous);

        for &code in &encoded_image[1..] {
            let current = if (code as usize) < dict.len() {
                dict[code as usize].clone()
            } else if code == next_code {
                let mut sequence = previous.clone();
                sequence.push(*previous.first()?);
                sequence
            } else {
                return None;
            };
            output.extend_from_slice(&current);

            if next_code < u16::MAX {
                let mut new_entry = previous.clone();
                new_entry.push(*current.first()?);
                dict.push(new_entry);
                next_code += 1;
            }

            previous = current;
        }
        Some(output)
    }
}
