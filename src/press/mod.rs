use raylib::prelude::*;
use std::slice;

pub mod codec;
pub mod huff;
pub mod lzw;

#[must_use]
pub fn data(img: &Image) -> &[u8] {
    unsafe {
        slice::from_raw_parts(
            img.data() as *const u8,
            (img.width * img.height) as usize * data_size(img),
        )
    }
}

#[must_use]
pub fn data_mut(img: &mut Image) -> &mut [u8] {
    unsafe {
        slice::from_raw_parts_mut(
            img.data() as *mut u8,
            (img.width * img.height) as usize * data_size(img),
        )
    }
}

#[must_use]
pub fn data_size(img: &Image) -> usize {
    match img.format() {
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE => 1,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8 => 3,
        _ => {
            panic!("formato errado fudeu")
        }
    }
}

pub fn delta_encode(channel: &mut [u8]) {
    let mut prev = 0;
    let mut tmp;
    for x in channel {
        tmp = prev;
        prev = *x;
        *x = x.wrapping_sub(tmp);
    }
}

pub fn delta_decode(data: &mut [u8]) {
    let mut prev = 0u8;

    for x in data {
        *x = x.wrapping_add(prev);
        prev = *x;
    }
}
