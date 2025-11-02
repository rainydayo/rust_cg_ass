use image::{ImageBuffer, Rgb};
use std::time::Instant;
use num_complex::Complex;
use hsv::hsv_to_rgb;

fn mandelbrot_escape_it(c: Complex<f64>, max_iter: u32) -> u32 {
    let mut z = Complex::new(0.0, 0.0);
    let mut i = 0;

    while i < max_iter && z.norm_sqr() <= 4.0 {
        z = z * z + c;
        i += 1;
    }

    i
}

fn main() {
    // ปรับได้
    let image_width: u32 = 1920;
    let image_height: u32 = 1080;
    let max_iterations: u32 = 1000;

    // พื้นที่ใน complex plane
    let x_min: f64 = -2.0;
    let x_max: f64 = 1.0;
    let y_min: f64 = -1.0;
    let y_max: f64 = 1.0;

    let mut imgbuf = ImageBuffer::new(image_width, image_height);

    let start = Instant::now();

    for y in 0..image_height {
        // map y -> imag ส่วนนี้คำนวณครั้งเดียวในแถว
        let cy = y_min + (y as f64 / (image_height - 1) as f64) * (y_max - y_min);

        for x in 0..image_width {
            // map x -> real
            let cx = x_min + (x as f64 / (image_width - 1) as f64) * (x_max - x_min);

            let c = Complex::new(cx, cy);
            let it = mandelbrot_escape_it(c, max_iterations);

            // สีแบบง่าย: ถ้าอยู่ในเซ็ตให้ดำ ถ้าหลุดให้ไล่โทน
            let pixel: Rgb<u8> = if it == max_iterations {
                Rgb([0, 0, 0])
            } else {
                // ทำให้สี smooth ขึ้นนิดนึงด้วย log
                let t = it as f64 / max_iterations as f64;
                let hue = 360.0 * t; // 0..360
                let (r, g, b) = hsv_to_rgb(hue, 1.0, 1.0);
                Rgb([r, g, b])
            };

            imgbuf.put_pixel(x, y, pixel);
        }
    }

    let duration = start.elapsed();
    println!("Rendering time: {:?}", duration);

    std::fs::create_dir_all("./out").unwrap();
    imgbuf.save("./out/mandelbrot_single.png").unwrap();
    println!("Image saved to ./out/mandelbrot_single.png");
}
