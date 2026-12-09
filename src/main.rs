use nokhwa::{
    Camera, pixel_format::{RgbAFormat, RgbFormat}, utils::{CameraIndex, RequestedFormat, RequestedFormatType},
};

use minifb::{Key, Window, WindowOptions};

fn main() {
    let index = CameraIndex::Index(0);
    let requested =RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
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

    while window.is_open() && !window.is_key_down(Key::Escape) {
        frame = camera.frame().unwrap();
        frame.decode_image_to_buffer::<RgbFormat>(&mut raw_bytes).unwrap();

        window
            .update_with_buffer(&buffer, width, height)
            .unwrap();
    }

    camera.stop_stream();
}
