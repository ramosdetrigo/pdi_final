use std::collections::HashMap;

pub struct LZW(Vec<u16>);

impl LZW {
    pub fn encode(og_data: &[u8]) -> Self {
        let mut dict: HashMap<Vec<u8>, u16> = (0u16..=255).map(|i| (vec![i as u8], i)).collect();
        let mut next_code: u16 = 256;
        let mut output = Vec::new();
        let mut crs = Vec::new(); // Currently recognized sequence
        println!("len_init: {}", dict.len());
        println!("log2_init: {}", (dict.len() as f32).log2());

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

        println!("len_final: {}", dict.len());
        println!("log2_final: {}", (dict.len() as f32).log2());
        Self(output)
    }

    pub fn decode(&self) -> Option<Vec<u8>> {
        let encoded_image = &self.0;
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
