use crate::models::Species;
use eframe::egui::{Color32, Painter, Pos2, Rect, Vec2};

const EGG_GRID: [&str; 16] = [
    "......1111......",
    "....11333311....",
    "...1333223331...",
    "..133224422331..",
    "..132244442231..",
    ".13322222222331.",
    ".13224422244231.",
    ".13244422444231.",
    ".13222222222231.",
    ".12222333322221.",
    "..122222222221..",
    "..122442222221..",
    "...1222222221...",
    "....11222211....",
    "......1111......",
    "................",
];

fn sprite_grid(species: &Species) -> [&'static str; 16] {
    match species {
        Species::Ferrisaur => [
            "..11........11..",
            ".1441......1441.",
            ".141..1111..141.",
            "..1..122221..1..",
            "....12333321....",
            "...1231221321...",
            "..122212212221..",
            ".12222222222221.",
            ".14222233222241.",
            "..112222222211..",
            "...1222222221...",
            "..121.1221.121..",
            ".121..1221..121.",
            ".11...1111...11.",
            "................",
            "................",
        ],
        Species::Pytholing => [
            "......1111......",
            "....11222211....",
            "...1233223321...",
            "...1212222121...",
            "...1222442221...",
            "....11222211....",
            ".....123321.....",
            "...1122332211...",
            "..122332233221..",
            "..122111111221..",
            "...1122222211...",
            "....12233221....",
            "...1221111221...",
            "...111....111...",
            "................",
            "................",
        ],
        Species::Nodepuff => [
            "....11....11....",
            "...1441..1441...",
            "....14111141....",
            "...1223333221...",
            "..123333333321..",
            ".12311333311321.",
            ".12313333331321.",
            ".12333433433321.",
            "..123333333321..",
            "..122233332221..",
            "...1122222211...",
            "..141.1221.141..",
            "..11..1221..11..",
            "......1111......",
            "................",
            "................",
        ],
        Species::Gophin => [
            "...11......11...",
            "..122111111221..",
            "..123333333321..",
            ".12311333311321.",
            ".12333344333321.",
            ".12233333333221.",
            "..122233332221..",
            "..122333333221..",
            ".12233333333221.",
            ".12122333322121.",
            "..1.12222221.1..",
            "....12211221....",
            "...1441..1441...",
            "...1111..1111...",
            "................",
            "................",
        ],
        Species::Segmantis => [
            ".11..........11.",
            "..11........11..",
            "...11.1111.11...",
            "....11222211....",
            "...1242222421...",
            "...1222332221...",
            "....11222211....",
            "..111223322111..",
            ".12211222211221.",
            ".121..1221..121.",
            ".11..122221..11.",
            "....121..121....",
            "...121....121...",
            "...11......11...",
            "................",
            "................",
        ],
        Species::Javalisk => [
            "..11........11..",
            ".1221......1221.",
            "..122111111221..",
            "...1233223321...",
            "..123122221321..",
            "..122224422221..",
            "...1122222211...",
            ".11.12333321.11.",
            "1421123333211241",
            "1221222222221221",
            ".11.12211221.11.",
            "....12211221....",
            "...1221..1221...",
            "...111....111...",
            "................",
            "................",
        ],
        Species::Rubygem => [
            "..11........11..",
            ".1421......1241.",
            ".14221111112241.",
            "..123333333321..",
            "..123133331321..",
            "..123334433321..",
            "...1223333221...",
            "..122442244221..",
            ".12233333333221.",
            ".121.122221.121.",
            "..1..122221..1..",
            "....12211221....",
            "...1221..1221...",
            "...111....111...",
            "................",
            "................",
        ],
        Species::Pixeltail => [
            ".....111111.....",
            "...1122332211...",
            "..123433334321..",
            "..123133331321..",
            "..122222222221..",
            "...1122332211...",
            "....12233221....",
            "...1222332221...",
            "..121122221121..",
            "..11..1221..11..",
            "......1221.111..",
            ".....122112441..",
            "....1221..111...",
            "....111.........",
            "................",
            "................",
        ],
        Species::Swiftraptor => [
            "......1111......",
            "....11333311....",
            "...1331333331...",
            "..144333333221..",
            "...11223322221..",
            ".11..12332221...",
            "12211233332211..",
            "123222333322221.",
            ".1122222222211..",
            "...1122222211...",
            "....121..121....",
            "....141..141....",
            "...111....111...",
            "................",
            "................",
            "................",
        ],
        Species::Shellpod => [
            "....11111111....",
            "..112244442211..",
            ".12244222244221.",
            ".12422233222421.",
            "1222233333322221",
            "1222222222222221",
            "1111111111111111",
            "..123322122331..",
            ".12313222223321.",
            ".1233322222221..",
            "..12221..1221...",
            "..1221....1221..",
            "..111......111..",
            "................",
            "................",
            "................",
        ],
    }
}

fn palette_for(species: Option<&Species>, shiny: bool) -> [Color32; 4] {
    let mut pal = match species {
        None => [
            Color32::from_rgb(41, 77, 56),
            Color32::from_rgb(184, 227, 197),
            Color32::from_rgb(255, 255, 255),
            Color32::from_rgb(126, 200, 152),
        ],
        Some(Species::Ferrisaur) => [
            Color32::from_rgb(35, 74, 52),
            Color32::from_rgb(126, 200, 152),
            Color32::from_rgb(185, 232, 200),
            Color32::from_rgb(232, 139, 114),
        ],
        Some(Species::Pytholing) => [
            Color32::from_rgb(34, 71, 50),
            Color32::from_rgb(143, 212, 164),
            Color32::from_rgb(213, 242, 220),
            Color32::from_rgb(240, 207, 123),
        ],
        Some(Species::Nodepuff) => [
            Color32::from_rgb(40, 74, 54),
            Color32::from_rgb(155, 224, 176),
            Color32::from_rgb(231, 250, 236),
            Color32::from_rgb(255, 228, 132),
        ],
        Some(Species::Gophin) => [
            Color32::from_rgb(32, 72, 66),
            Color32::from_rgb(130, 212, 200),
            Color32::from_rgb(204, 242, 236),
            Color32::from_rgb(244, 181, 155),
        ],
        Some(Species::Segmantis) => [
            Color32::from_rgb(40, 63, 53),
            Color32::from_rgb(149, 191, 169),
            Color32::from_rgb(215, 235, 224),
            Color32::from_rgb(164, 217, 108),
        ],
        Some(Species::Javalisk) => [
            Color32::from_rgb(43, 71, 53),
            Color32::from_rgb(132, 194, 152),
            Color32::from_rgb(209, 237, 217),
            Color32::from_rgb(232, 168, 124),
        ],
        Some(Species::Rubygem) => [
            Color32::from_rgb(48, 71, 58),
            Color32::from_rgb(164, 217, 181),
            Color32::from_rgb(234, 247, 238),
            Color32::from_rgb(232, 144, 164),
        ],
        Some(Species::Pixeltail) => [
            Color32::from_rgb(35, 74, 54),
            Color32::from_rgb(156, 224, 182),
            Color32::from_rgb(228, 249, 235),
            Color32::from_rgb(180, 167, 232),
        ],
        Some(Species::Swiftraptor) => [
            Color32::from_rgb(34, 70, 58),
            Color32::from_rgb(143, 217, 190),
            Color32::from_rgb(218, 245, 235),
            Color32::from_rgb(242, 184, 128),
        ],
        Some(Species::Shellpod) => [
            Color32::from_rgb(32, 61, 44),
            Color32::from_rgb(115, 179, 137),
            Color32::from_rgb(195, 230, 206),
            Color32::from_rgb(166, 196, 138),
        ],
    };

    if shiny {
        pal[1] = Color32::from_rgb(180, 232, 210);
        pal[3] = Color32::from_rgb(245, 215, 110);
    }
    pal
}

pub fn draw_pixel_sprite(
    painter: &Painter,
    rect: Rect,
    species: Option<&Species>,
    stage_tier: u8,
    shiny: bool,
    bob_px: f32,
) {
    draw_pixel_sprite_with_lock(painter, rect, species, stage_tier, shiny, bob_px, false);
}

pub fn draw_pixel_sprite_with_lock(
    painter: &Painter,
    rect: Rect,
    species: Option<&Species>,
    stage_tier: u8,
    shiny: bool,
    bob_px: f32,
    locked: bool,
) {
    let grid = match species {
        Some(sp) => sprite_grid(sp),
        None => EGG_GRID,
    };
    let mut pal = palette_for(species, shiny);
    if locked {
        let sil = Color32::from_rgba_unmultiplied(90, 125, 103, 95);
        pal = [sil, sil, sil, sil];
    }

    // Grow sprite slightly with evolution stage (1 -> 78%, 2 -> 86%, 3 -> 93%, 4 -> 100%)
    let growth = match stage_tier {
        1 => 0.78,
        2 => 0.86,
        3 => 0.93,
        _ => 1.0,
    };
    let base_dim = rect.width().min(rect.height()) * if species.is_some() { growth } else { 0.88 };
    let px = (base_dim / 16.0).floor().max(1.0);
    let origin = Pos2::new(
        (rect.center().x - 8.0 * px).round(),
        (rect.center().y - 8.0 * px + bob_px).round(),
    );

    if !locked && species.is_some() && stage_tier >= 2 {
        let aura_color = if stage_tier >= 4 {
            Color32::from_rgba_unmultiplied(230, 200, 110, 55)
        } else {
            Color32::from_rgba_unmultiplied(126, 200, 152, 48)
        };
        let aura_rect = Rect::from_min_size(
            Pos2::new(origin.x + 2.0 * px, origin.y + 2.0 * px),
            Vec2::splat(12.0 * px),
        );
        painter.rect_filled(aura_rect, 0.0, aura_color);
    }

    for (y, row) in grid.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            let color = match ch {
                b'1' => pal[0],
                b'2' => pal[1],
                b'3' => pal[2],
                b'4' => pal[3],
                _ => continue,
            };
            let cell = Rect::from_min_size(
                Pos2::new(origin.x + x as f32 * px, origin.y + y as f32 * px),
                Vec2::splat(px),
            );
            painter.rect_filled(cell, 0.0, color);
        }
    }

    if !locked && species.is_some() && stage_tier >= 3 {
        let crown = if stage_tier >= 4 {
            Color32::from_rgb(230, 200, 110)
        } else {
            Color32::from_rgb(126, 200, 152)
        };
        for cx in [6, 7, 8, 9] {
            let cell = Rect::from_min_size(
                Pos2::new(origin.x + cx as f32 * px, origin.y),
                Vec2::splat(px),
            );
            painter.rect_filled(cell, 0.0, crown);
        }
    }

    if !locked && (shiny || (species.is_some() && stage_tier >= 4)) {
        let star = Color32::from_rgb(230, 200, 110);
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(origin.x + px, origin.y + 2.0 * px), Vec2::splat(px)),
            0.0,
            star,
        );
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(origin.x + 14.0 * px, origin.y + 3.0 * px),
                Vec2::splat(px),
            ),
            0.0,
            star,
        );
    }

    // Draw pixel padlock overlay if locked
    if locked {
        let lock_c = Color32::from_rgb(31, 61, 43);
        let lp = (px * 0.9).max(2.0);
        let lx = (rect.center().x - 2.5 * lp).round();
        let ly = (rect.center().y - 2.5 * lp).round();
        // Shackle
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(lx + lp, ly), Vec2::new(3.0 * lp, lp)),
            0.0,
            lock_c,
        );
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(lx + lp, ly + lp), Vec2::splat(lp)),
            0.0,
            lock_c,
        );
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(lx + 3.0 * lp, ly + lp), Vec2::splat(lp)),
            0.0,
            lock_c,
        );
        // Body
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(lx, ly + 2.0 * lp), Vec2::new(5.0 * lp, 3.5 * lp)),
            0.0,
            lock_c,
        );
    }
}
