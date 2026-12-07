use rand::{RngExt, SeedableRng, rngs::StdRng};
use raylib::prelude::*;
use rayon::prelude::*;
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
    let mut centroids: Vec<[f32; 3]> = initialize_centroids(&vet_data, k);
    let n = vet_data.len();

    // Loop de conversão
    let mut clusters = vec![0usize; n];

    for _ in 0..iter {
        // Verificar em qual cluster cada ponto pertence
        clusters
            .par_iter_mut()
            .enumerate()
            .for_each(|(i, cluster)| {
                let ponto = &vet_data[i];

                let mut best_cluster = 0;
                let mut best_dist = distance_squared(ponto, &centroids[0]);

                #[allow(clippy::needless_range_loop)]
                for j in 1..k {
                    let dist = distance_squared(ponto, &centroids[j]);
                    if dist < best_dist {
                        best_dist = dist;
                        best_cluster = j;
                    }
                }

                *cluster = best_cluster;
            });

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
            .par_iter()
            .zip(new_centroides.par_iter())
            .map(|(old, new)| distance_squared(old, new))
            .sum();

        centroids = new_centroides;

        if diff < 1.0e-12 {
            break;
        }
    }
    (centroids, clusters)
}

fn initialize_centroids(data: &[[f32; 3]], k: usize) -> Vec<[f32; 3]> {
    // Verificações iniciais
    assert!(!data.is_empty(), "data não pode estar vazio");
    assert!(k > 0, "k deve ser maior que zero");
    assert!(
        k <= data.len(),
        "k não pode ser maior que o número de pontos"
    );

    let n = data.len();
    let mut rng = StdRng::seed_from_u64(3);
    let mut centroids = Vec::with_capacity(k);
    let mut distancias = vec![0.0_f32; n];

    // Primeiro centróide: aleatório
    centroids.push(data[rng.random_range(0..data.len())]);

    // Criação dos centróides restantes
    while centroids.len() < k {
        // Cálculo das distâncias ao quadrado
        // dos centróides mais próximos, o que
        // servirá de peso para escolher um ponto
        // como próximo centróide
        distancias.par_iter_mut().enumerate().for_each(|(i, dist)| {
            let ponto = &data[i];
            let mut min_dist = distance_squared(ponto, &centroids[0]);

            for centroid in &centroids {
                let d = distance_squared(ponto, centroid);
                if d < min_dist {
                    min_dist = d;
                }
            }

            *dist = min_dist
        });

        let total: f32 = distancias.iter().sum();
        if total <= 0.0 || !total.is_finite() {
            let indice = data
                .par_iter()
                .position_first(|ponto| !centroids.contains(ponto))
                .expect("não foi possível escolher outro centroide");
            centroids.push(data[indice]);
            continue;
        }

        let limiar = rng.random_range(0.0..total);
        let mut acumulado = 0.0;

        let indice = distancias
            .iter()
            .position(|&peso| {
                acumulado += peso;
                acumulado > limiar
            })
            .unwrap_or(distancias.len() - 1);

        centroids.push(data[indice]);
    }

    centroids
}

#[inline(always)]
fn distance_squared(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}
