use nokhwa::{
    Camera, pixel_format::{RgbFormat}, utils::{CameraIndex, RequestedFormat, RequestedFormatType, Resolution},
};

use minifb::{Key, Window, WindowOptions};

use nalgebra::DMatrix;

const N: usize = 30;

fn main() {
    let index = CameraIndex::Index(0);
    let requested = RequestedFormat::new::<RgbFormat>(RequestedFormatType::HighestResolution(Resolution::new(640, 480)));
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
    let mut recent_frames = DMatrix::<f64>::zeros(width * height, N);

    let mut col = 0;
    let mut filled = 0;

    camera.open_stream().unwrap();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        frame = camera.frame().unwrap();
        frame.decode_image_to_buffer::<RgbFormat>(&mut raw_bytes).unwrap();

        let mut column = recent_frames.column_mut(col);

        for ((rgb_pixel, display_pixel), gray_value) in raw_bytes
            .chunks_exact(3)
            .zip(buffer.iter_mut())
            .zip(column.iter_mut())
        {
            let red = u32::from(rgb_pixel[0]);
            let green = u32::from(rgb_pixel[1]);
            let blue = u32::from(rgb_pixel[2]);

            *gray_value = 0.299 * f64::from(red) + 0.587 * f64::from(green) + 0.114 * f64::from(blue);
            *display_pixel = (red << 16) | (green << 8) | blue;
        }
        
        col = (col + 1) % N;
        if filled < N {
            filled += 1;
        }

        window
            .update_with_buffer(&buffer, width, height)
            .unwrap();
    }

    camera.stop_stream().unwrap();
}
