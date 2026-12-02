#![allow(clippy::too_many_arguments)]
use raylib::prelude::*;
mod trans;

#[derive(Clone, Copy)]
enum Pick {
    Bucket,
    Crop,
    Skeleton,
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .log_level(TraceLogLevel::LOG_ERROR)
        .size(1280, 720)
        .resizable()
        .title("raylib")
        .build();

    let mut image: Option<Image> = Image::load_image("mia.jpeg").ok();
    image
        .as_mut()
        .unwrap()
        .set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8);
    let mut texture: Option<Texture2D> = rl
        .load_texture_from_image(&thread, image.as_ref().unwrap())
        .ok();
    let mut picking: Option<Pick> = None;
    let mut slider = 100.0;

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

            tools_gui(
                &mut d,
                &thread,
                image.as_mut().unwrap(),
                texture.as_mut().unwrap(),
                &mut picking,
                &mut slider,
                tx,
                ty,
                scale,
            );

            // Remove image button
            if d.gui_button(Rectangle::new(20.0, 20.0, 40.0, 40.0), "#113#") {
                image = None;
                texture = None;
            }
        } else {
            // Select image button
            if d.gui_button(Rectangle::new(20.0, 20.0, 40.0, 40.0), "#03#")
                && let Some(file_path) = rfd::FileDialog::new()
                    .add_filter("Image", &["png", "jpg", "jpeg", "webp", "bmp"])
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

fn tools_gui(
    d: &mut RaylibDrawHandle,
    thread: &RaylibThread,
    image: &mut Image,
    texture: &mut Texture2D,
    picking: &mut Option<Pick>,
    slider: &mut f32,
    tx: f32,
    ty: f32,
    scale: f32,
) {
    if picking.is_none() {
        const TOOLS: [(&str, Pick); 3] = [
            ("#29#", Pick::Bucket),
            ("#231#", Pick::Crop),
            ("#152#", Pick::Skeleton),
        ];

        TOOLS.iter().enumerate().for_each(|(i, (label, pick))| {
            if d.gui_button(
                Rectangle::new(20.0, 70.0 + 50.0 * i as f32, 40.0, 40.0),
                label,
            ) {
                *picking = Some(*pick);
                d.set_mouse_cursor(MouseCursor::MOUSE_CURSOR_CROSSHAIR);
            }
        });

        d.gui_slider(
            Rectangle::new(20.0, 660.0, 160.0, 40.0),
            "0",
            "255",
            slider,
            0.0,
            255.0,
        );
        d.gui_label(Rectangle::new(90.0, 660.0, 40.0, 40.0), slider.to_string());
    }

    if let Some(pick) = picking {
        if d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_RIGHT) {
            d.set_mouse_cursor(MouseCursor::MOUSE_CURSOR_DEFAULT);
            *picking = None;
        } else if d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            let (x, y) = reverse_transform(
                d.get_mouse_x() as f32,
                d.get_mouse_y() as f32,
                tx,
                ty,
                scale,
            );
            match pick {
                Pick::Bucket => {
                    trans::morphological_fill(image, x as i32, y as i32, *slider as u8, Color::RED);
                }
                Pick::Crop => {
                    trans::connected_components(image, x as i32, y as i32, *slider as u8);
                }
                Pick::Skeleton => {
                    trans::skeletonize(image, *slider as u8, Color::RED);
                }
            }
            *texture = d.load_texture_from_image(thread, image).unwrap();
            d.set_mouse_cursor(MouseCursor::MOUSE_CURSOR_DEFAULT);
            *picking = None;
        }
    }
}

fn reverse_transform(x: f32, y: f32, tx: f32, ty: f32, scale: f32) -> (f32, f32) {
    ((x - tx) / scale, (y - ty) / scale)
}
