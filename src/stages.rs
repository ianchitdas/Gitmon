use eframe::egui::{self, Color32, ColorImage, Painter, Pos2, Rect, TextureHandle, TextureOptions, Vec2};
use std::collections::VecDeque;

const STAGE_BYTES: [&[u8]; 10] = [
    include_bytes!("../assets/gitmon_stages/01_egg.jpg"),
    include_bytes!("../assets/gitmon_stages/02_hatchling.jpg"),
    include_bytes!("../assets/gitmon_stages/03_child.jpg"),
    include_bytes!("../assets/gitmon_stages/04_young.jpg"),
    include_bytes!("../assets/gitmon_stages/05_adolescent.jpg"),
    include_bytes!("../assets/gitmon_stages/06_adult.jpg"),
    include_bytes!("../assets/gitmon_stages/07_advanced.jpg"),
    include_bytes!("../assets/gitmon_stages/08_elite.jpg"),
    include_bytes!("../assets/gitmon_stages/09_legendary.jpg"),
    include_bytes!("../assets/gitmon_stages/10_ultimate.jpg"),
];

pub struct StageTextures {
    pub stages: Vec<TextureHandle>,
    pub icon: Option<TextureHandle>,
}

impl StageTextures {
    pub fn load(ctx: &egui::Context) -> Self {
        let mut stages = Vec::with_capacity(10);
        for (i, bytes) in STAGE_BYTES.iter().enumerate() {
            let color_img = decode_clean_sprite(bytes, 256);
            let tex = ctx.load_texture(
                format!("gitmon_stage_{}", i + 1),
                color_img,
                TextureOptions::NEAREST,
            );
            stages.push(tex);
        }

        let icon_img = decode_clean_sprite(include_bytes!("../assets/gitmon_icon.png"), 128);
        let icon = Some(ctx.load_texture("gitmon_app_icon", icon_img, TextureOptions::NEAREST));

        Self { stages, icon }
    }
}

fn is_neutral_bg(p: [u8; 4]) -> bool {
    let [r, g, b, a] = p;
    if a < 30 {
        return true;
    }
    let max_c = r.max(g).max(b);
    let min_c = r.min(g).min(b);
    (max_c - min_c) <= 18 && min_c >= 165
}

fn decode_clean_sprite(bytes: &[u8], max_dim: u32) -> ColorImage {
    let Ok(dyn_img) = image::load_from_memory(bytes) else {
        return ColorImage::new([1, 1], Color32::TRANSPARENT);
    };
    let resized = dyn_img.resize(max_dim, max_dim, image::imageops::FilterType::Nearest);
    let mut rgba = resized.to_rgba8();
    let (w, h) = rgba.dimensions();

    // Flood-fill from image borders to remove baked-in checkerboard background
    let mut visited = vec![false; (w * h) as usize];
    let mut queue = VecDeque::new();

    for x in 0..w {
        queue.push_back((x, 0));
        queue.push_back((x, h.saturating_sub(1)));
    }
    for y in 0..h {
        queue.push_back((0, y));
        queue.push_back((w.saturating_sub(1), y));
    }

    while let Some((x, y)) = queue.pop_front() {
        let idx = (y * w + x) as usize;
        if visited[idx] {
            continue;
        }
        visited[idx] = true;
        let px = rgba.get_pixel(x, y).0;
        if is_neutral_bg(px) {
            rgba.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
            if x > 0 {
                queue.push_back((x - 1, y));
            }
            if x + 1 < w {
                queue.push_back((x + 1, y));
            }
            if y > 0 {
                queue.push_back((x, y - 1));
            }
            if y + 1 < h {
                queue.push_back((x, y + 1));
            }
        }
    }

    // Clear bottom-right watermark area if any faint pixels remain
    let wm_x = (w as f32 * 0.88) as u32;
    let wm_y = (h as f32 * 0.93) as u32;
    for y in wm_y..h {
        for x in wm_x..w {
            let px = rgba.get_pixel(x, y).0;
            if is_neutral_bg(px) || (px[0] > 120 && px[1] > 120 && px[2] > 120 && px[0].abs_diff(px[2]) < 20) {
                rgba.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
            }
        }
    }

    ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw())
}

pub fn draw_stage_image(
    painter: &Painter,
    rect: Rect,
    tex: &TextureHandle,
    bob_px: f32,
    locked: bool,
    lock_color: Color32,
) {
    let draw_rect = rect.translate(Vec2::new(0.0, bob_px));
    let tint = if locked {
        Color32::from_rgba_unmultiplied(40, 58, 72, 90)
    } else {
        Color32::WHITE
    };

    painter.image(
        tex.id(),
        draw_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        tint,
    );

    if locked {
        let lp = (rect.width().min(rect.height()) * 0.065).clamp(2.5, 6.0);
        let lx = (rect.center().x - 2.5 * lp).round();
        let ly = (rect.center().y - 2.5 * lp).round();
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(lx + lp, ly), Vec2::new(3.0 * lp, lp)),
            0.0,
            lock_color,
        );
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(lx + lp, ly + lp), Vec2::splat(lp)),
            0.0,
            lock_color,
        );
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(lx + 3.0 * lp, ly + lp), Vec2::splat(lp)),
            0.0,
            lock_color,
        );
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(lx, ly + 2.0 * lp), Vec2::new(5.0 * lp, 3.5 * lp)),
            0.0,
            lock_color,
        );
    }
}
