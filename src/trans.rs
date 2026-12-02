#![allow(dead_code)]
use std::slice;

use raylib::prelude::*;
use rayon::prelude::*;

pub fn threshold(img: &mut Image, threshold: u8) {
    let pixel_data = data_mut(img);
    pixel_data
        .par_iter_mut()
        .for_each(|p| *p = if *p > threshold { 255 } else { 0 });
}

pub fn data(img: &Image) -> &[u8] {
    unsafe {
        slice::from_raw_parts(
            img.data() as *const u8,
            (img.width * img.height) as usize * data_size(img),
        )
    }
}

pub fn data_mut(img: &mut Image) -> &mut [u8] {
    unsafe {
        slice::from_raw_parts_mut(
            img.data() as *mut u8,
            (img.width * img.height) as usize * data_size(img),
        )
    }
}

pub fn data_size(img: &Image) -> usize {
    match img.format() {
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE => 1,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8 => 3,
        _ => {
            panic!("formato errado fudeu")
        }
    }
}

pub fn morphological_fill(img: &mut Image, x: i32, y: i32, t: u8, color: Color) {
    let width = img.width as usize;
    let height = img.height as usize;
    let size = width * height;

    let mut map = img.clone();
    map.color_grayscale();
    map.set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE);
    threshold(&mut map, t);
    if map.get_color(x, y) == Color::BLACK {
        map.color_invert();
    }
    let map_data = data(&map);

    let mut hole = vec![0u8; size];
    let mut buf = vec![0u8; size];
    hole[x as usize + y as usize * width] = 255;
    loop {
        dilate_and_mask(&hole, &mut buf, map_data, width, height);
        if hole.par_iter().zip(&buf).all(|(a, b)| a == b) {
            break;
        }
        std::mem::swap(&mut hole, &mut buf);
    }

    data_mut(img)
        .par_chunks_mut(3)
        .zip(hole.par_iter())
        .for_each(|(img_p, &hole_p)| {
            if hole_p == 255 {
                img_p[0] = color.r;
                img_p[1] = color.g;
                img_p[2] = color.b;
            }
        });
}

fn dilate_and_mask(src: &[u8], dst: &mut [u8], mask: &[u8], width: usize, height: usize) {
    dst.par_iter_mut().enumerate().for_each(|(i, p)| {
        let x = i % width;
        let y = i / width;

        let mut max = src[i];
        if x > 0 {
            max = max.max(src[x - 1 + y * width]);
        }
        if x + 1 < width {
            max = max.max(src[x + 1 + y * width]);
        }
        if y > 0 {
            max = max.max(src[x + (y - 1) * width]);
        }
        if y + 1 < height {
            max = max.max(src[x + (y + 1) * width]);
        }
        *p = max & mask[i]
    });
}

pub fn connected_components(img: &mut Image, x: i32, y: i32, t: u8) {
    let width = img.width as usize;
    let height = img.height as usize;
    let size = width * height;

    let mut map = img.clone();
    map.color_grayscale();
    map.set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE);
    threshold(&mut map, t);
    if map.get_color(x, y) == Color::BLACK {
        map.color_invert();
    }
    let map_data = data(&map);

    let mut hole = vec![0u8; size];
    let mut buf = vec![0u8; size];
    hole[x as usize + y as usize * width] = 255;
    loop {
        dilate_and_mask(&hole, &mut buf, map_data, width, height);
        if hole.par_iter().zip(&buf).all(|(a, b)| a == b) {
            break;
        }
        std::mem::swap(&mut hole, &mut buf);
    }

    data_mut(img)
        .par_chunks_mut(3)
        .zip(hole.par_iter())
        .for_each(|(img_p, &hole_p)| {
            if hole_p != 255 {
                img_p[0] = 0;
                img_p[1] = 0;
                img_p[2] = 0;
            }
        });
}

pub fn skeletonize(img: &mut Image, t: u8, color: Color) {
    let width = img.width as usize;
    let height = img.height as usize;
    let size = width * height;

    let mut map = img.clone();
    map.color_grayscale();
    map.set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE);
    threshold(&mut map, t);

    let mut buf_ero = data(&map).to_vec();
    let mut buf_ero_next = vec![0u8; size];
    let mut buf_dil = vec![0u8; size];
    let mut skeleton = vec![0u8; size];

    loop {
        // erosão e abertura
        let empty = erode(&buf_ero, &mut buf_ero_next, width, height);
        dilate(&buf_ero_next, &mut buf_dil, width, height);

        skeleton
            .par_iter_mut()
            .zip(buf_ero.par_iter())
            .zip(buf_dil.par_iter())
            .for_each(|((s, &e), &o)| {
                if e == 255 && o == 0 {
                    *s = 255;
                }
            });

        if empty {
            break;
        }

        std::mem::swap(&mut buf_ero, &mut buf_ero_next);
    }

    // overlay do esqueleto na imagem
    data_mut(img)
        .par_chunks_mut(3)
        .zip(skeleton.par_iter())
        .for_each(|(p, &s)| {
            if s == 255 {
                p[0] = color.r;
                p[1] = color.g;
                p[2] = color.b;
            }
        });
}

// retorna true se todos os vizinhos são pretos (cor = 0)
fn erode(src: &[u8], dst: &mut [u8], width: usize, height: usize) -> bool {
    dst.par_iter_mut()
        .enumerate()
        .map(|(i, p)| {
            let x = i % width;
            let y = i / width;

            // 0 se vizinho fora da imagem
            let v = if x == 0 || y == 0 || x + 1 == width || y + 1 == height {
                0
            } else {
                src[i]
                    .min(src[i - 1])
                    .min(src[i + 1])
                    .min(src[i - width])
                    .min(src[i + width])
            };
            *p = v;
            v == 0
        })
        .reduce(|| true, |a, b| a && b)
}

fn dilate(src: &[u8], dst: &mut [u8], width: usize, height: usize) {
    dst.par_iter_mut().enumerate().for_each(|(i, p)| {
        let x = i % width;
        let y = i / width;

        let mut max = src[i];
        if x > 0 {
            max = max.max(src[i - 1]);
        }
        if x + 1 < width {
            max = max.max(src[i + 1]);
        }
        if y > 0 {
            max = max.max(src[i - width]);
        }
        if y + 1 < height {
            max = max.max(src[i + width]);
        }
        *p = max;
    });
}
