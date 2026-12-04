#![allow(clippy::too_many_arguments)]

use std::time;

use raylib::prelude::*;

mod press;

use crate::press::codec::CompressedImage;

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

            // Save compressed button
            if d.gui_button(Rectangle::new(20.0, 70.0, 40.0, 40.0), "#2#") {
                let timer = time::Instant::now();
                let compressed_img = CompressedImage::from_image(&img);
                println!("{}ms to compress", timer.elapsed().as_micros() as f32 / 1000.);

                let timer = time::Instant::now();
                compressed_img.save("benchmark.jp").unwrap();
                println!("{}ms to save", timer.elapsed().as_micros() as f32 / 1000.);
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
