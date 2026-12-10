use nokhwa::{
    Camera, pixel_format::{RgbFormat}, utils::{CameraIndex, RequestedFormat, RequestedFormatType},
};

use minifb::{Key, Window, WindowOptions};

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

    camera.open_stream().unwrap();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        frame = camera.frame().unwrap();
        frame.decode_image_to_buffer::<RgbFormat>(&mut raw_bytes).unwrap();

        for i in 0..buffer.len() {
            buffer[i] = u32::from(raw_bytes[3 * i]) << 16 | u32::from(raw_bytes[3 * i + 1]) << 8 | u32::from(raw_bytes[3 * i + 2]);
        }

        window
            .update_with_buffer(&buffer, width, height)
            .unwrap();
    }

    camera.stop_stream().unwrap();
}
