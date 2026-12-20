use nokhwa::{
    Camera,
    pixel_format::RgbFormat,
    utils::{CameraIndex, RequestedFormat, RequestedFormatType, Resolution},
};

use minifb::{Key, Window, WindowOptions};

use nalgebra::{DMatrix, DVector, SymmetricEigen};

const N: usize = 30;
const K: usize = 1;
const TAU: f64 = 20.0;
const DILATION_RADIUS: usize = 7;

fn main() {
    let dual = std::env::args().any(|arg| arg == "--dual");

    let mut camera = Camera::new(
        CameraIndex::Index(0),
        RequestedFormat::new::<RgbFormat>(RequestedFormatType::HighestResolution(Resolution::new(
            640, 480,
        ))),
    )
    .unwrap();

    let width = camera.resolution().width() as usize;
    let height = camera.resolution().height() as usize;

    let mut display_buffer = vec![0; width * height];
    let mut side_by_side = vec![0; if dual { width * 2 * height } else { 0 }];

    let mut window = Window::new(
        if dual {
            "Window - Dual Mode - ESC to exit"
        } else {
            "Window - ESC to exit"
        },
        if dual { width * 2 } else { width },
        height,
        WindowOptions::default(),
    )
    .unwrap();

    window.set_target_fps(60);

    let mut rgb_bytes = vec![0u8; width * height * 3];
    let mut recent_frames = DMatrix::<f64>::zeros(width * height, N);
    let mut gram = DMatrix::<f64>::zeros(N, N);
    let mut background = DVector::<f64>::zeros(width * height);
    let mut mask_buffer = vec![false; width * height];
    let mut dilation_buffer = vec![false; width * height];

    let mut next_column = 0;
    let mut stored_frames = 0;

    camera.open_stream().unwrap();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let Ok(frame) = camera.frame() else {
            window.update();
            continue;
        };
        if frame
            .decode_image_to_buffer::<RgbFormat>(&mut rgb_bytes)
            .is_err()
        {
            window.update();
            continue;
        }

        let mut current_frame_column = recent_frames.column_mut(next_column);

        for (rgb_pixel, gray_value) in rgb_bytes
            .chunks_exact(3)
            .zip(current_frame_column.iter_mut())
        {
            let red = u32::from(rgb_pixel[0]);
            let green = u32::from(rgb_pixel[1]);
            let blue = u32::from(rgb_pixel[2]);

            *gray_value =
                0.299 * f64::from(red) + 0.587 * f64::from(green) + 0.114 * f64::from(blue);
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

            background.gemv(1.0, &recent_frames, &background_weights, 0.0);

            for ((mask, &pixel), &background_value) in mask_buffer
                .iter_mut()
                .zip(recent_frames.column(newest).iter())
                .zip(background.iter())
            {
                *mask = (pixel - background_value).abs() > TAU;
            }

            for y in 0..height {
                let row_start = y * width;
                let mut count: usize = (0..=DILATION_RADIUS.min(width - 1))
                    .map(|j| mask_buffer[row_start + j] as usize)
                    .sum();

                for x in 0..width {
                    if x > 0 {
                        if x + DILATION_RADIUS < width {
                            count += mask_buffer[row_start + x + DILATION_RADIUS] as usize;
                        }
                        if x >= DILATION_RADIUS + 1 {
                            count -= mask_buffer[row_start + x - DILATION_RADIUS - 1] as usize;
                        }
                    }

                    dilation_buffer[row_start + x] = count > 0;
                }
            }

            for x in 0..width {
                let mut count: usize = (0..=DILATION_RADIUS.min(height - 1))
                    .map(|j| dilation_buffer[j * width + x] as usize)
                    .sum();

                for y in 0..height {
                    if y > 0 {
                        if y + DILATION_RADIUS < height {
                            count += dilation_buffer[(y + DILATION_RADIUS) * width + x] as usize;
                        }
                        if y >= DILATION_RADIUS + 1 {
                            count -=
                                dilation_buffer[(y - DILATION_RADIUS - 1) * width + x] as usize;
                        }
                    }

                    mask_buffer[y * width + x] = count > 0;
                }
            }
        }

        for ((rgb_pixel, display_pixel), &mask) in rgb_bytes
            .chunks_exact(3)
            .zip(display_buffer.iter_mut())
            .zip(mask_buffer.iter())
        {
            if !mask {
                let red = u32::from(rgb_pixel[0]);
                let green = u32::from(rgb_pixel[1]);
                let blue = u32::from(rgb_pixel[2]);

                *display_pixel = (red << 16) | (green << 8) | (blue);
            }
        }

        if dual {
            for ((row, rgb_row), display_row) in side_by_side
                .chunks_exact_mut(width * 2)
                .zip(rgb_bytes.chunks_exact(width * 3))
                .zip(display_buffer.chunks_exact(width))
            {
                let (left, right) = row.split_at_mut(width);

                for (pixel, rgb_pixel) in left.iter_mut().zip(rgb_row.chunks_exact(3)) {
                    let red = u32::from(rgb_pixel[0]);
                    let green = u32::from(rgb_pixel[1]);
                    let blue = u32::from(rgb_pixel[2]);

                    *pixel = (red << 16) | (green << 8) | (blue);
                }

                right.copy_from_slice(display_row);
            }

            window
                .update_with_buffer(&side_by_side, width * 2, height)
                .unwrap();
        } else {
            window
                .update_with_buffer(&display_buffer, width, height)
                .unwrap();
        }
    }

    camera.stop_stream().unwrap();
}
