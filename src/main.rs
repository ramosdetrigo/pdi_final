#![allow(clippy::too_many_arguments)]
use std::{fs::File, io::Write};

use raylib::prelude::*;

mod press;
use press::{data, huff::HuffTable};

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
    let mut texture: Option<Texture2D> = rl
        .load_texture_from_image(&thread, image.as_ref().unwrap())
        .ok();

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

            // Calculate probabilities
            if d.gui_button(Rectangle::new(20.0, 70.0, 40.0, 40.0), "#123#") {
                let mut img2 = img.clone();
                img2.set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8);

                let img2_data = data(&img2).chunks(3);
                let mut img2_r: Vec<u8> = vec![];
                let mut img2_g: Vec<u8> = vec![];
                let mut img2_b: Vec<u8> = vec![];

                for data in img2_data {
                    img2_r.push(data[0]);
                    img2_g.push(data[1]);
                    img2_b.push(data[2]);
                }

                let huff_table_r = HuffTable::from_data(&img2_r);
                let huff_table_g = HuffTable::from_data(&img2_g);
                let huff_table_b = HuffTable::from_data(&img2_b);

                let (encoded_data_r, _remainder_r) = huff_table_r.encode(&img2_r);
                let (encoded_data_g, _remainder_g) = huff_table_g.encode(&img2_g);
                let (encoded_data_b, _remainder_b) = huff_table_b.encode(&img2_b);

                let encoded_data_full: Vec<u8> = encoded_data_r
                    .into_iter()
                    .chain(encoded_data_g.into_iter())
                    .chain(encoded_data_b.into_iter())
                    .collect();

                let mut f = File::create("benchmark.jp").unwrap();
                f.write_all(&encoded_data_full).unwrap();

//                 let decoded_data = huff_table.decode(&encoded_data, remainder);
//                 let mut new_img = Image::gen_image_color(img.width, img.height, Color::BLACK);
//                 new_img.set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8);
//
//                 let new_img_data_mut = data_mut(&mut new_img);
//                 for (i, pixel) in decoded_data.into_iter().enumerate() {
//                     new_img_data_mut[i] = pixel;
//                 }
//                 println!("rewrite!");
//
//                 image = Some(new_img);
//                 texture = d
//                     .load_texture_from_image(&thread, image.as_ref().unwrap())
//                     .ok()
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
                    .add_filter("Image", &["bmp"])
                    .pick_file()
            {
                image = Image::load_image(&file_path.to_string_lossy()).ok();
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
