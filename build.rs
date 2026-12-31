use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if cfg!(target_os = "windows") {
        let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
        let ico_path = out_dir.join("odak.ico");
        let sizes: [u32; 6] = [16, 32, 48, 64, 128, 256];
        write_png_ico(&ico_path, &sizes).expect("Failed to generate odak.ico");

        let assets_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets");
        let _ = std::fs::create_dir_all(&assets_dir);
        let _ = std::fs::copy(&ico_path, assets_dir.join("fullfokus.ico"));

        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_path.to_str().expect("Valid UTF-8 path"));
        res.set("ProductName", "Full Föküs");
        res.set("FileDescription", "Full Föküs");
        res.set("FileVersion", "3.2.0");
        res.set("ProductVersion", "3.2.0");
        res.set("LegalCopyright", "Full Föküs (MIT)");
        if let Err(err) = res.compile() {
            println!("cargo:warning=Could not embed Windows icon: {err}");
        }
    }
}

fn sdf_round_box(px: f32, py: f32, half: f32, radius: f32) -> f32 {
    let dx = px.abs() - half + radius;
    let dy = py.abs() - half + radius;
    let ox = dx.max(0.0);
    let oy = dy.max(0.0);
    (ox * ox + oy * oy).sqrt() + dx.max(dy).min(0.0) - radius
}

fn blend(dst: [f32; 4], src: [f32; 3], alpha: f32) -> [f32; 4] {
    let a = alpha.clamp(0.0, 1.0);
    let out_a = a + dst[3] * (1.0 - a);
    if out_a <= 1e-6 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    [
        (src[0] * a + dst[0] * dst[3] * (1.0 - a)) / out_a,
        (src[1] * a + dst[1] * dst[3] * (1.0 - a)) / out_a,
        (src[2] * a + dst[2] * dst[3] * (1.0 - a)) / out_a,
        out_a,
    ]
}

fn render_icon_rgba(size: u32) -> Vec<u8> {
    let samples = if size >= 128 { 2u32 } else { 4u32 };
    let bg_top = [229.0 / 255.0, 70.0 / 255.0, 62.0 / 255.0]; // #E5463E Lava crimson
    let bg_bot = [196.0 / 255.0, 48.0 / 255.0, 40.0 / 255.0]; // #C43028
    let fg = [250.0 / 255.0, 248.0 / 255.0, 244.0 / 255.0];
    let mut out = vec![0u8; (size * size * 4) as usize];

    let ring_r = 0.48f32;
    let ring_half_w = 0.105f32;
    let gap_center = -std::f32::consts::FRAC_PI_4;
    let gap_half = 0.44f32;
    let cap1 = gap_center + gap_half;
    let cap2 = gap_center - gap_half;
    let c1x = ring_r * cap1.cos();
    let c1y = ring_r * cap1.sin();
    let c2x = ring_r * cap2.cos();
    let c2y = ring_r * cap2.sin();

    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..samples {
                for sx in 0..samples {
                    let fx = (x as f32 + (sx as f32 + 0.5) / samples as f32) / size as f32;
                    let fy = (y as f32 + (sy as f32 + 0.5) / samples as f32) / size as f32;
                    let px = fx * 2.0 - 1.0;
                    let py = fy * 2.0 - 1.0;

                    let mut col = [0.0f32; 4];
                    let sq_d = sdf_round_box(px, py, 0.94, 0.44);
                    if sq_d <= 0.0 {
                        let t = fy.clamp(0.0, 1.0);
                        let bg = [
                            bg_top[0] + (bg_bot[0] - bg_top[0]) * t,
                            bg_top[1] + (bg_bot[1] - bg_top[1]) * t,
                            bg_top[2] + (bg_bot[2] - bg_top[2]) * t,
                        ];
                        col = blend(col, bg, 1.0);
                    }

                    let r = (px * px + py * py).sqrt();
                    let angle = py.atan2(px);
                    let mut diff = angle - gap_center;
                    while diff > std::f32::consts::PI {
                        diff -= std::f32::consts::TAU;
                    }
                    while diff < -std::f32::consts::PI {
                        diff += std::f32::consts::TAU;
                    }

                    let in_ring = (r - ring_r).abs() <= ring_half_w && diff.abs() > gap_half;
                    let d1 = ((px - c1x).powi(2) + (py - c1y).powi(2)).sqrt();
                    let d2 = ((px - c2x).powi(2) + (py - c2y).powi(2)).sqrt();
                    let in_dot = r <= 0.145;

                    if in_ring || d1 <= ring_half_w || d2 <= ring_half_w || in_dot {
                        col = blend(col, fg, 1.0);
                    }

                    acc[0] += col[0];
                    acc[1] += col[1];
                    acc[2] += col[2];
                    acc[3] += col[3];
                }
            }

            let inv = 1.0 / (samples * samples) as f32;
            let idx = ((y * size + x) * 4) as usize;
            out[idx] = (acc[0] * inv * 255.0).round() as u8;
            out[idx + 1] = (acc[1] * inv * 255.0).round() as u8;
            out[idx + 2] = (acc[2] * inv * 255.0).round() as u8;
            out[idx + 3] = (acc[3] * inv * 255.0).round() as u8;
        }
    }

    out
}

fn encode_png(size: u32, rgba: &[u8]) -> Vec<u8> {
    let mut buf = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut buf, size, size);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("PNG header");
        writer.write_image_data(rgba).expect("PNG write");
    }
    buf
}

fn write_png_ico(path: &PathBuf, sizes: &[u32]) -> std::io::Result<()> {
    let entries: Vec<(u32, Vec<u8>)> = sizes
        .iter()
        .map(|&s| {
            let rgba = render_icon_rgba(s);
            (s, encode_png(s, &rgba))
        })
        .collect();

    let mut file = File::create(path)?;
    file.write_all(&0u16.to_le_bytes())?; // reserved
    file.write_all(&1u16.to_le_bytes())?; // icon type
    file.write_all(&(entries.len() as u16).to_le_bytes())?;

    let mut offset = 6u32 + 16u32 * entries.len() as u32;
    for (size, data) in &entries {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        file.write_all(&[dim, dim, 0, 0])?;
        file.write_all(&1u16.to_le_bytes())?;
        file.write_all(&32u16.to_le_bytes())?;
        file.write_all(&(data.len() as u32).to_le_bytes())?;
        file.write_all(&offset.to_le_bytes())?;
        offset += data.len() as u32;
    }

    for (_, data) in &entries {
        file.write_all(data)?;
    }

    Ok(())
}
