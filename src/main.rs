#![allow(clippy::chunks_exact_to_as_chunks)]
#![allow(clippy::too_many_arguments)]

mod press;

use press::codec::CompressedImage;
use raylib::prelude::*;
use std::{env, time};

fn main() {
    let (mut rl, thread) = raylib::init()
        .log_level(TraceLogLevel::LOG_ERROR)
        .size(1280, 720)
        .resizable()
        .title("raylib")
        .build();

    let mut image: Option<Image> = Image::load_image("benchmark.bmp").ok();
    image
        .as_mut()
        .unwrap()
        .set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8);

    //     let data_red: Vec<u8> = data(image.as_ref().unwrap())
    //         .chunks_exact(3)
    //         .map(|chunk| chunk[0])
    //         .collect();
    //     let lzw_u8 = unsafe {
    //         let lzw = Lzw::encode(&data_red);
    //         let (ptr, length, capacity) = lzw.0.into_raw_parts();
    //         Vec::from_raw_parts(ptr as *mut u8, length * 2, capacity * 2)
    //     };
    //     let huff = huff::HuffTable::from_data(&lzw_u8);
    //
    //     println!("OG SIZE (bytes): {}", data_red.len());
    //     println!("LZW SIZE (bytes): {}", lzw_u8.len());
    //     println!("HUFF SIZE (bytes): {}", huff.encode(&lzw_u8).0.len());

    // let new_data = Lzw::decode(&lzw).unwrap();
    // let imgdata = data_mut(image.as_mut().unwrap());
    // for (i, p) in new_data.iter().enumerate() {
    //     imgdata[i * 3] = *p;
    // }

    let mut texture: Option<Texture2D> = rl
        .load_texture_from_image(&thread, image.as_ref().unwrap())
        .ok();

    let mut quality = 3f32;
    let mut kmeans = true;
    let mut bitmask = true;
    let mut delta = true;

    rl.gui_set_style(GuiControl::DEFAULT, GuiDefaultProperty::TEXT_SIZE, 24);

    while !rl.window_should_close() {
        let (screen_w, screen_h) = (rl.get_screen_width() as f32, rl.get_screen_height() as f32);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

        if let Some(img) = &image {
            let (img_w, img_h) = (img.width as f32, img.height as f32);
            let scale = f32::min(screen_w / img_w, screen_h / img_h);
            let (tx, ty) = (
                (screen_w - img_w * scale) / 2.0,
                (screen_h - img_h * scale) / 2.0,
            );

            let mut guard = d.rl_push_matrix();
            guard.rl_translatef(tx, ty, 0.0);
            guard.rl_scalef(scale, scale, 1.0);
            guard.draw_texture(texture.as_ref().unwrap(), 0, 0, Color::WHITE);
            drop(guard);

            d.gui_check_box(Rectangle::new(40., 500., 40., 40.), "delta", &mut delta);
            d.gui_check_box(Rectangle::new(40., 550., 40., 40.), "bitmask", &mut bitmask);
            d.gui_check_box(Rectangle::new(40., 600., 40., 40.), "kmeans", &mut kmeans);
            if kmeans {
                d.gui_slider(
                    Rectangle::new(40., 650., 240., 40.),
                    "min",
                    "max",
                    &mut quality,
                    1.0,
                    32.0,
                );
                d.gui_label(
                    Rectangle::new(140., 650., 240., 40.),
                    format!("{}", quality.round() * 8.),
                );
            }
            quality = quality.round();

            // Save compressed button
            if d.gui_button(Rectangle::new(20.0, 70.0, 40.0, 40.0), "#2#")
                && let Some(file_path) = rfd::FileDialog::new()
                    .set_directory(env::current_dir().unwrap())
                    .save_file()
            {
                let timer = time::Instant::now();
                let compressed_img =
                    CompressedImage::encode(img, quality as u32 * 8, kmeans, bitmask, delta);
                println!("{}ms to compress", timer.elapsed().as_micros() as f32 / 1e3);

                let path = if file_path.is_empty() {
                    "benchmark.jp"
                } else {
                    &file_path.to_string_lossy()
                };

                let timer = time::Instant::now();
                compressed_img.save(path).unwrap();
                println!("{}ms to save", timer.elapsed().as_micros() as f32 / 1e3);
            }

            // Remove image button
            if d.gui_button(Rectangle::new(20.0, 20.0, 40.0, 40.0), "#113#") {
                image = None;
                texture = None;
            }
        } else {
            // Select image button
            if d.gui_button(Rectangle::new(20.0, 20.0, 40.0, 40.0), "#03#")
                && let Some(file_path) = rfd::FileDialog::new()
                    .set_directory(env::current_dir().unwrap())
                    .add_filter("Image", &["bmp", "jp"])
                    .pick_file()
            {
                let path = file_path.to_string_lossy();
                image = if path.ends_with(".jp") {
                    CompressedImage::load_from_file(&path)
                        .ok()
                        .map(|compressed| compressed.decode())
                } else {
                    Image::load_image(&path).ok()
                };
                image
                    .as_mut()
                    .unwrap()
                    .set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8);
                texture = d
                    .load_texture_from_image(&thread, image.as_ref().unwrap())
                    .ok();
            }
        }
    }
}
