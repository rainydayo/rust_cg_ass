use image::{ImageBuffer, Rgb};
use std::time::Instant;
use num_complex::Complex;
use rayon::prelude::*;
use hsv::hsv_to_rgb;

fn mandelbrot_escape(c: Complex<f64>, max_iter: u32) -> u32 {
    let mut z = Complex::new(0.0, 0.0);
    let mut i = 0;
    while i < max_iter && z.norm_sqr() <= 4.0 {
        z = z * z + c;
        i += 1;
    }
    i
}

fn main() {
    let image_width: u32 = 1920;
    let image_height: u32 = 1080;
    let max_iterations: u32 = 1000;

    let mut imgbuf = ImageBuffer::new(image_width, image_height);

    // พื้นที่ complex
    let x_min: f64 = -2.0;
    let x_max: f64 = 1.0;
    let y_min: f64 = -1.0;
    let y_max: f64 = 1.0;

    let start = Instant::now();

    // 8.2: คำนวณทุกพิกเซลแบบขนาน
    let pixels: Vec<(u32, u32, Rgb<u8>)> = (0..image_height)
        .into_par_iter()                  // ให้แต่ละแถวรันคนละ thread
        .flat_map_iter(|y| {
            let cy = y_min + (y as f64 / (image_height - 1) as f64) * (y_max - y_min);

            (0..image_width).map(move |x| {
                let cx = x_min + (x as f64 / (image_width - 1) as f64) * (x_max - x_min);

                let c = Complex::new(cx, cy);
                let it = mandelbrot_escape(c, max_iterations);

                let pixel = if it == max_iterations {
                    // อยู่ในเซ็ต → ดำ
                    Rgb([0, 0, 0])
                } else {
                    // หลุด → ไล่สีตามจำนวน iteration
                    let t = it as f64 / max_iterations as f64;
                    let hue = 360.0 * t;
                    let (r, g, b) = hsv_to_rgb(hue, 1.0, 1.0);
                    Rgb([r, g, b])
                };

                (x, y, pixel)
            })
        })
        .collect();

    // เขียนลง buffer (ส่วนนี้ไม่ต้อง parallel ก็ได้)
    for (x, y, pixel) in pixels {
        imgbuf.put_pixel(x, y, pixel);
    }

    let duration = start.elapsed();
    println!("Rendering time (parallel): {:?}", duration);

    std::fs::create_dir_all("./out").unwrap();
    imgbuf.save("./out/mandelbrot_multi.png").unwrap();
    println!("Image saved to ./out/mandelbrot_multi.png");
}
