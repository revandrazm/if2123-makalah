use std::collections::VecDeque;

use nokhwa::{
    Camera, pixel_format::{RgbFormat}, utils::{CameraIndex, RequestedFormat, RequestedFormatType},
};

use minifb::{Key, Window, WindowOptions};

const N: usize = 30;

fn main() {
    let index = CameraIndex::Index(0);
    let requested = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
    let mut camera = Camera::new(index, requested).unwrap();

    let mut frame = camera.frame().unwrap();
    let width = usize::try_from(frame.resolution().width()).unwrap();
    let height = usize::try_from(frame.resolution().height()).unwrap();

    let mut buffer = vec![0; width * height];

    let mut window = Window::new(
        "Window - ESC to exit",
        width,
        height,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });

    window.set_target_fps(60);

    let mut raw_bytes = vec![0u8; width * height * 3];
    let mut gray = vec![0f64; width * height];
    let mut recent_frames = VecDeque::with_capacity(N);

    camera.open_stream().unwrap();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        frame = camera.frame().unwrap();
        frame.decode_image_to_buffer::<RgbFormat>(&mut raw_bytes).unwrap();

        for i in 0..buffer.len() {
            let red = u32::from(raw_bytes[3 * i]);
            let green = u32::from(raw_bytes[3 * i + 1]);
            let blue = u32::from(raw_bytes[3 * i + 2]);

            gray[i] = 0.299 * f64::from(red) + 0.587 * f64::from(green) + 0.114 * f64::from(blue);

            buffer[i] = (red << 16) | (green << 8) | blue;
        }

        if recent_frames.len() >= N {
            recent_frames.pop_front();
        }
        recent_frames.push_back(gray.clone());

        window
            .update_with_buffer(&buffer, width, height)
            .unwrap();
    }

    camera.stop_stream().unwrap();
}
