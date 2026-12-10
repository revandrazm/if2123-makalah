use nokhwa::{
    Camera, pixel_format::RgbFormat, utils::{CameraIndex, RequestedFormat, RequestedFormatType, Resolution},
};

use minifb::{Key, Window, WindowOptions};

use nalgebra::{DMatrix, DVector, SymmetricEigen};

const N: usize = 30;
const K: usize = 1;
const TAU: f64 = 30.0;

fn main() {
    let mut camera = Camera::new(
        CameraIndex::Index(0),
        RequestedFormat::new::<RgbFormat>(RequestedFormatType::HighestResolution(Resolution::new(640, 480)))
    ).unwrap();

    let width = camera.resolution().width() as usize;
    let height = camera.resolution().height() as usize;

    let mut display_buffer = vec![0; width * height];

    let mut window = Window::new(
        "Window - ESC to exit",
        width,
        height,
        WindowOptions::default(),
    ).unwrap();

    window.set_target_fps(60);

    let mut rgb_bytes = vec![0u8; width * height * 3];
    let mut recent_frames = DMatrix::<f64>::zeros(width * height, N);
    let mut gram = DMatrix::<f64>::zeros(N, N);
    let mut mask_buffer = vec![false; width * height];

    let mut next_column = 0;
    let mut stored_frames = 0;

    camera.open_stream().unwrap();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let frame = camera.frame().unwrap();
        frame.decode_image_to_buffer::<RgbFormat>(&mut rgb_bytes).unwrap();

        let mut current_frame_column = recent_frames.column_mut(next_column);

        for ((rgb_pixel, display_pixel), gray_value) in rgb_bytes
            .chunks_exact(3)
            .zip(display_buffer.iter_mut())
            .zip(current_frame_column.iter_mut())
        {
            let red = u32::from(rgb_pixel[0]);
            let green = u32::from(rgb_pixel[1]);
            let blue = u32::from(rgb_pixel[2]);

            *gray_value = 0.299 * f64::from(red) + 0.587 * f64::from(green) + 0.114 * f64::from(blue);
            *display_pixel = (red << 16) | (green << 8) | blue;
        }

        let new_dots = recent_frames.tr_mul(&recent_frames.column(next_column));
        gram.set_column(next_column, &new_dots);
        gram.set_row(next_column, &new_dots.transpose());

        let newest = next_column;
        
        next_column = (next_column + 1) % N;
        if stored_frames < N {
            stored_frames += 1;
        }

        if stored_frames == N {
            let eigen = SymmetricEigen::new(gram.clone());

            let mut order: Vec<usize> = (0..N).collect();
            order.sort_by(|&a, &b| eigen.eigenvalues[b].total_cmp(&eigen.eigenvalues[a]));
            let top_indices = &order[..K];

            let largest_eigenvalue = eigen.eigenvalues[order[0]];
            let mut background_weights = DVector::<f64>::zeros(N);

            for &i in top_indices {
                let lambda_i = eigen.eigenvalues[i];
                if lambda_i <= largest_eigenvalue * 1e-10 {
                    continue;
                }

                let v_i = eigen.eigenvectors.column(i);
                let c_i = new_dots.dot(&v_i) / lambda_i;
                background_weights.axpy(c_i, &v_i, 1.0);
            }

            let background = &recent_frames * &background_weights;
            let residual = recent_frames.column(newest) - &background;

            for (mask, &residue) in mask_buffer.iter_mut().zip(residual.iter()) {
                *mask = residue.abs() > TAU;
            }
        }

        window
            .update_with_buffer(&display_buffer, width, height)
            .unwrap();
    }

    camera.stop_stream().unwrap();
}
