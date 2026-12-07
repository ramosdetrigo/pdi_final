use anyhow::Result;
use std::{
    fs::File,
    io::{Read, Write},
};

use raylib::prelude::*;
use rayon::prelude::*;

use crate::press::{
    data, data_mut, delta_decode, delta_encode,
    huff::{HuffTable, InverseHuffTable},
    k_means,
};

pub struct CompressedImage {
    width: u16,
    height: u16,

    ihuff_r: InverseHuffTable,
    ihuff_g: InverseHuffTable,
    ihuff_b: InverseHuffTable,

    data_r: Vec<u8>,
    data_g: Vec<u8>,
    data_b: Vec<u8>,

    remainder_r: u8,
    remainder_g: u8,
    remainder_b: u8,
}

impl CompressedImage {
    #[must_use]
    pub fn encode(image: &Image, quality: u32, kmeans: bool, bitmask: bool, delta: bool) -> Self {
        assert!(
            image.format() == PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8,
            "invalid image format"
        );

        let img_channels = data(image).chunks_exact(3);
        let mut img2: Vec<[u8; 3]> = vec![];

        for pixel in img_channels {
            img2.push([pixel[0], pixel[1], pixel[2]]);
        }

        let (mut img2_r, mut img2_g, mut img2_b): (Vec<u8>, Vec<u8>, Vec<u8>) = if kmeans {
            let (centroids, labels) = k_means(&img2, 1000, (quality as usize).min(img2.len()));

            let r: Vec<u8> = labels
                .iter()
                .map(|&i| centroids[i][0].round().clamp(0.0, 255.0) as u8)
                .collect();
            let g: Vec<u8> = labels
                .iter()
                .map(|&i| centroids[i][1].round().clamp(0.0, 255.0) as u8)
                .collect();
            let b: Vec<u8> = labels
                .iter()
                .map(|&i| centroids[i][2].round().clamp(0.0, 255.0) as u8)
                .collect();

            (r, g, b)
        } else {
            let size = img2.len();
            let (mut r, mut g, mut b) = (
                Vec::with_capacity(size),
                Vec::with_capacity(size),
                Vec::with_capacity(size),
            );
            img2.iter().for_each(|pixel| {
                r.push(pixel[0]);
                g.push(pixel[1]);
                b.push(pixel[2]);
            });
            (r, g, b)
        };

        if bitmask {
            const LSB_MASK: u8 = 0b1111_1100;
            for canal in [&mut img2_r, &mut img2_g, &mut img2_b] {
                for valor in canal.iter_mut() {
                    *valor &= LSB_MASK;
                }
            }
        }

        let mut encoded_data: Vec<(InverseHuffTable, Vec<u8>, u8)> =
            [&mut img2_r, &mut img2_g, &mut img2_b]
                .into_par_iter()
                .map(|channel_data| {
                    if delta {
                        delta_encode(channel_data);
                    }
                    let huff_table = HuffTable::from_data(channel_data);
                    let (data, remainder) = huff_table.encode(channel_data);

                    (huff_table.inverse(), data, remainder)
                })
                .collect();

        let b = encoded_data.pop().unwrap();
        let g = encoded_data.pop().unwrap();
        let r = encoded_data.pop().unwrap();

        Self {
            width: image.width as u16,
            height: image.height as u16,

            ihuff_r: r.0,
            ihuff_g: g.0,
            ihuff_b: b.0,

            data_r: r.1,
            data_g: g.1,
            data_b: b.1,

            remainder_r: r.2,
            remainder_g: g.2,
            remainder_b: b.2,
        }
    }

    #[must_use]
    pub fn decode(&self) -> Image {
        let mut out = Image::gen_image_color(self.width as i32, self.height as i32, Color::WHITE);
        out.set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8);

        let decoded: Vec<Vec<u8>> = [
            (&self.ihuff_r, &self.data_r, self.remainder_r),
            (&self.ihuff_g, &self.data_g, self.remainder_g),
            (&self.ihuff_b, &self.data_b, self.remainder_b),
        ]
        .par_iter()
        .map(|(ihuff, data, remainder)| {
            let mut decoded = ihuff.decode(data, *remainder);
            delta_decode(&mut decoded);
            decoded
        })
        .collect();

        data_mut(&mut out)
            .par_chunks_mut(3)
            .enumerate()
            .for_each(|(i, pixel)| {
                pixel[0] = decoded[0][i];
                pixel[1] = decoded[1][i];
                pixel[2] = decoded[2][i];
            });

        out
    }

    // HEADER:
    // 1: image width                                (u16)
    // 2: image height                               (u16)
    // 3-5: inverse huffman tables sizes for r,g,b   (u32)
    // 6-8: data sizes for r,g,b                     (u32)
    // 9-11: remainder sizes for r,g,b data           (u8)
    // ----------------------------------------------------
    // BODY:
    // 12-14: inverse huffman tables for r,g,b     (&[u8])
    // 15-17: data for r,g,b                       (&[u8])
    pub fn save(&self, filename: &str) -> Result<()> {
        let ihuff_r = self.ihuff_r.serialize();
        let ihuff_g = self.ihuff_g.serialize();
        let ihuff_b = self.ihuff_b.serialize();

        let ihuff_r_size = ihuff_r.len() as u32;
        let ihuff_g_size = ihuff_g.len() as u32;
        let ihuff_b_size = ihuff_b.len() as u32;

        let data_r_size = self.data_r.len() as u32;
        let data_g_size = self.data_g.len() as u32;
        let data_b_size = self.data_b.len() as u32;

        let mut f = File::create(filename).unwrap();

        f.write_all(&self.width.to_be_bytes())?;
        f.write_all(&self.height.to_be_bytes())?;

        f.write_all(&ihuff_r_size.to_be_bytes())?;
        f.write_all(&ihuff_g_size.to_be_bytes())?;
        f.write_all(&ihuff_b_size.to_be_bytes())?;

        f.write_all(&data_r_size.to_be_bytes())?;
        f.write_all(&data_g_size.to_be_bytes())?;
        f.write_all(&data_b_size.to_be_bytes())?;

        f.write_all(&[self.remainder_r, self.remainder_g, self.remainder_b])?;

        f.write_all(&ihuff_r)?;
        f.write_all(&ihuff_g)?;
        f.write_all(&ihuff_b)?;

        f.write_all(&self.data_r)?;
        f.write_all(&self.data_g)?;
        f.write_all(&self.data_b)?;

        Ok(())
    }

    pub fn load_from_file(filename: &str) -> Result<Self> {
        let mut f = File::open(filename)?;

        // height, sizes and remainders
        let mut width_buf: [u8; 2] = [0; 2];
        let mut height_buf: [u8; 2] = [0; 2];

        let mut ihuff_sizes_buf: [[u8; 4]; 3] = [[0; 4]; 3];
        let mut data_sizes_buf: [[u8; 4]; 3] = [[0; 4]; 3];

        let mut remainders: [u8; 3] = [0; 3];

        f.read_exact(&mut width_buf)?;
        f.read_exact(&mut height_buf)?;

        f.read_exact(&mut ihuff_sizes_buf[0])?;
        f.read_exact(&mut ihuff_sizes_buf[1])?;
        f.read_exact(&mut ihuff_sizes_buf[2])?;

        f.read_exact(&mut data_sizes_buf[0])?;
        f.read_exact(&mut data_sizes_buf[1])?;
        f.read_exact(&mut data_sizes_buf[2])?;

        f.read_exact(&mut remainders)?;

        // calculate sizes from reading
        let ihuff_size_r = u32::from_be_bytes(ihuff_sizes_buf[0]);
        let ihuff_size_g = u32::from_be_bytes(ihuff_sizes_buf[1]);
        let ihuff_size_b = u32::from_be_bytes(ihuff_sizes_buf[2]);

        let data_size_r = u32::from_be_bytes(data_sizes_buf[0]);
        let data_size_g = u32::from_be_bytes(data_sizes_buf[1]);
        let data_size_b = u32::from_be_bytes(data_sizes_buf[2]);

        // actual data readings
        let mut ihuff_r_buf = vec![0u8; ihuff_size_r as usize];
        let mut ihuff_g_buf = vec![0u8; ihuff_size_g as usize];
        let mut ihuff_b_buf = vec![0u8; ihuff_size_b as usize];

        let mut data_r = vec![0u8; data_size_r as usize];
        let mut data_g = vec![0u8; data_size_g as usize];
        let mut data_b = vec![0u8; data_size_b as usize];

        f.read_exact(&mut ihuff_r_buf)?;
        f.read_exact(&mut ihuff_g_buf)?;
        f.read_exact(&mut ihuff_b_buf)?;

        f.read_exact(&mut data_r)?;
        f.read_exact(&mut data_g)?;
        f.read_exact(&mut data_b)?;

        Ok(Self {
            width: u16::from_be_bytes(width_buf),
            height: u16::from_be_bytes(height_buf),

            ihuff_r: InverseHuffTable::deserialize(&ihuff_r_buf),
            ihuff_g: InverseHuffTable::deserialize(&ihuff_g_buf),
            ihuff_b: InverseHuffTable::deserialize(&ihuff_b_buf),

            data_r,
            data_g,
            data_b,

            remainder_r: remainders[0],
            remainder_g: remainders[1],
            remainder_b: remainders[2],
        })
    }
}
