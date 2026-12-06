use raylib::prelude::*;
use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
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

pub fn k_means(data: &[[u8; 3]], iter: usize, k: usize) -> (Vec<[f32; 3]>, Vec<usize>) {
    assert!(!data.is_empty(), "data não pode estar vazia");
    assert!(k > 0, "k precisa ser maior que zero");
    assert!(iter > 0, "iter precisa ser maior que zero");
    // Primeira inicialização dos centróides e da informação
    let vet_data: Vec<[f32; 3]> = data
        .iter()
        .map(|pixel| [pixel[0] as f32, pixel[1] as f32, pixel[2] as f32])
        .collect();
    let r = |i| rand::random_range(0..i) as usize;
    let mut centroids: Vec<[f32; 3]> = (0..k).map(|_| vet_data[r(vet_data.len())]).collect();

    // Loop de conversão
    let mut clusters: Vec<usize> = Vec::new();
    for _ in 0..iter {
        // Verificar em qual cluster cada ponto pertence
        clusters = vet_data
            .par_iter()
            .map(|ponto| {
                centroids
                    .par_iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        distance_euclidean(ponto, a).total_cmp(&distance_euclidean(ponto, b))
                    })
                    .map(|(indice, _)| indice)
                    .expect("É necessário pelo menos um centróide")
            })
            .collect();

        // Atualizar centróides

        // Calculando as somas e a quantidade de elementos por cluster
        let (somas, count) = vet_data.iter().zip(clusters.iter()).fold(
            (vec![[0.0; 3]; k], vec![0_usize; k]),
            |(mut acc_s, mut acc_c), (ponto, &centroid)| {
                acc_s[centroid][0] += ponto[0];
                acc_s[centroid][1] += ponto[1];
                acc_s[centroid][2] += ponto[2];
                acc_c[centroid] += 1;
                (acc_s, acc_c)
            },
        );

        // Calculando novos centroides
        let new_centroides: Vec<[f32; 3]> = somas
            .par_iter()
            .zip(count.par_iter())
            .enumerate()
            .map(|(i, (s, c))| {
                if *c == 0 {
                    centroids[i]
                } else {
                    let n = *c as f32;
                    [s[0] / n, s[1] / n, s[2] / n]
                }
            })
            .collect();

        // Verificar convergência
        let diff: f32 = centroids
            .clone()
            .par_iter()
            .zip(new_centroides.par_iter())
            .map(|(old, new)| distance_euclidean(old, new))
            .sum();

        centroids = new_centroides;

        if diff < 1.0e-6 {
            break;
        }
    }
    (centroids, clusters)
}

fn distance_euclidean(ponto_a: &[f32; 3], ponto_b: &[f32; 3]) -> f32 {
    (ponto_a[0] - ponto_b[0]).powf(2.0)
        + (ponto_a[1] - ponto_b[1]).powf(2.0)
        + (ponto_a[2] - ponto_b[2]).powf(2.0)
}
