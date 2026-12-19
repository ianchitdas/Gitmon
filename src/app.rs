use crate::creature::{hatch_creature, sync_creature_with_github};
use crate::github::{fetch_github_snapshot, parse_github_url, GitHubTarget};
use crate::models::{Creature, EvolutionStage, GitHubSnapshot, SaveData, ThemeKind};
use crate::sound::{SfxEvent, SoundEngine};
use crate::stages::{draw_stage_image, StageTextures};
use crate::storage::{load_save, persist_save};
use eframe::egui::{
    self, Align, Color32, FontFamily, Frame, Layout, Margin, Rect, RichText, Rounding, ScrollArea,
    Stroke, Vec2,
};
use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    bg_dot: Color32,
    surface: Color32,
    surface_soft: Color32,
    surface_tint: Color32,
    border: Color32,
    border_strong: Color32,
    ink: Color32,
    ink_muted: Color32,
    accent: Color32,
    accent_dark: Color32,
    accent_ink: Color32,
    badge_gold: Color32,
    err_bg: Color32,
    err_border: Color32,
    err_ink: Color32,
}

fn palette_for_theme(theme: &ThemeKind) -> Palette {
    match theme {
        ThemeKind::PastelMint => Palette {
            bg: Color32::from_rgb(245, 251, 246),
            bg_dot: Color32::from_rgb(218, 240, 224),
            surface: Color32::WHITE,
            surface_soft: Color32::from_rgb(235, 248, 239),
            surface_tint: Color32::from_rgb(214, 242, 223),
            border: Color32::from_rgb(174, 220, 188),
            border_strong: Color32::from_rgb(102, 174, 128),
            ink: Color32::from_rgb(34, 60, 40),
            ink_muted: Color32::from_rgb(88, 124, 98),
            accent: Color32::from_rgb(138, 212, 162),
            accent_dark: Color32::from_rgb(76, 152, 104),
            accent_ink: Color32::from_rgb(22, 46, 28),
            badge_gold: Color32::from_rgb(222, 118, 148), // GitMon blossom pink highlight
            err_bg: Color32::from_rgb(253, 240, 242),
            err_border: Color32::from_rgb(217, 124, 134),
            err_ink: Color32::from_rgb(107, 41, 48),
        },
        ThemeKind::ButterCream => Palette {
            bg: Color32::from_rgb(254, 251, 238),
            bg_dot: Color32::from_rgb(242, 233, 194),
            surface: Color32::from_rgb(255, 254, 248),
            surface_soft: Color32::from_rgb(250, 245, 216),
            surface_tint: Color32::from_rgb(246, 234, 176),
            border: Color32::from_rgb(226, 206, 142),
            border_strong: Color32::from_rgb(178, 150, 74),
            ink: Color32::from_rgb(64, 52, 24),
            ink_muted: Color32::from_rgb(126, 110, 68),
            accent: Color32::from_rgb(244, 218, 120),
            accent_dark: Color32::from_rgb(184, 150, 56),
            accent_ink: Color32::from_rgb(52, 40, 14),
            badge_gold: Color32::from_rgb(102, 174, 128), // Mint crest highlight
            err_bg: Color32::from_rgb(253, 240, 242),
            err_border: Color32::from_rgb(217, 124, 134),
            err_ink: Color32::from_rgb(107, 41, 48),
        },
        ThemeKind::BlossomPink => Palette {
            bg: Color32::from_rgb(254, 246, 249),
            bg_dot: Color32::from_rgb(245, 218, 228),
            surface: Color32::WHITE,
            surface_soft: Color32::from_rgb(252, 237, 242),
            surface_tint: Color32::from_rgb(248, 218, 229),
            border: Color32::from_rgb(236, 186, 204),
            border_strong: Color32::from_rgb(206, 108, 142),
            ink: Color32::from_rgb(64, 34, 46),
            ink_muted: Color32::from_rgb(138, 94, 112),
            accent: Color32::from_rgb(242, 162, 190),
            accent_dark: Color32::from_rgb(194, 92, 128),
            accent_ink: Color32::from_rgb(52, 20, 34),
            badge_gold: Color32::from_rgb(102, 174, 128),
            err_bg: Color32::from_rgb(253, 236, 238),
            err_border: Color32::from_rgb(217, 124, 124),
            err_ink: Color32::from_rgb(107, 41, 41),
        },
        ThemeKind::ForestNight => Palette {
            bg: Color32::from_rgb(22, 34, 26),
            bg_dot: Color32::from_rgb(34, 52, 40),
            surface: Color32::from_rgb(29, 44, 34),
            surface_soft: Color32::from_rgb(36, 56, 42),
            surface_tint: Color32::from_rgb(48, 76, 56),
            border: Color32::from_rgb(76, 118, 88),
            border_strong: Color32::from_rgb(138, 212, 162),
            ink: Color32::from_rgb(238, 248, 236),
            ink_muted: Color32::from_rgb(168, 204, 178),
            accent: Color32::from_rgb(138, 212, 162),
            accent_dark: Color32::from_rgb(84, 160, 110),
            accent_ink: Color32::from_rgb(18, 34, 22),
            badge_gold: Color32::from_rgb(244, 218, 120),
            err_bg: Color32::from_rgb(66, 30, 38),
            err_border: Color32::from_rgb(214, 108, 124),
            err_ink: Color32::from_rgb(252, 214, 220),
        },
    }
}

enum AsyncResult {
    Hatched {
        snapshot: GitHubSnapshot,
        nickname: String,
    },
    Synced {
        snapshot: GitHubSnapshot,
    },
    Error(String),
}

pub struct GitMonApp {
    save: SaveData,
    textures: StageTextures,
    sound: SoundEngine,
    github_input: String,
    nickname_input: String,
    rename_input: String,
    status_msg: Option<(String, bool)>,
    busy: bool,
    rt: tokio::runtime::Runtime,
    http: reqwest::Client,
    tx: Sender<AsyncResult>,
    rx: Receiver<AsyncResult>,
}

impl GitMonApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let save = load_save();
        let pal = palette_for_theme(&save.theme);
        apply_theme(&cc.egui_ctx, &pal, matches!(save.theme, ThemeKind::ForestNight));
        let textures = StageTextures::load(&cc.egui_ctx);

        let rename_input = save
            .creature
            .as_ref()
            .map(|c| c.nickname.clone())
            .unwrap_or_default();

        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Failed to create tokio runtime");

        let (tx, rx) = mpsc::channel();

        Self {
            save,
            textures,
            sound: SoundEngine::new(),
            github_input: String::new(),
            nickname_input: String::new(),
            rename_input,
            status_msg: None,
            busy: false,
            rt,
            http: reqwest::Client::new(),
            tx,
            rx,
        }
    }

    fn start_hatch(&mut self, raw_url: String, nickname: String) {
        match parse_github_url(&raw_url) {
            Ok(target) => {
                self.busy = true;
                self.status_msg = None;
                let tx = self.tx.clone();
                let http = self.http.clone();
                self.rt.spawn(async move {
                    match fetch_github_snapshot(&http, &target).await {
                        Ok(snapshot) => {
                            let _ = tx.send(AsyncResult::Hatched { snapshot, nickname });
                        }
                        Err(e) => {
                            let _ = tx.send(AsyncResult::Error(e));
                        }
                    }
                });
            }
            Err(e) => {
                self.status_msg = Some((e, true));
            }
        }
    }

    fn start_sync(&mut self, creature: &Creature) {
        self.busy = true;
        self.status_msg = None;
        let target = GitHubTarget {
            username: creature.github.username.clone(),
            repo: creature.github.target_repo.clone(),
        };
        let tx = self.tx.clone();
        let http = self.http.clone();
        self.rt.spawn(async move {
            match fetch_github_snapshot(&http, &target).await {
                Ok(snapshot) => {
                    let _ = tx.send(AsyncResult::Synced { snapshot });
                }
                Err(e) => {
                    let _ = tx.send(AsyncResult::Error(e));
                }
            }
        });
    }

    fn poll_async(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            self.busy = false;
            match msg {
                AsyncResult::Hatched { snapshot, nickname } => {
                    let mut creature = hatch_creature(snapshot);
                    let nick = nickname.trim();
                    if !nick.is_empty() {
                        creature.nickname = nick.chars().take(28).collect();
                    }
                    let msg = format!(
                        "Loaded {}! Stage: {} ({} commits · {} XP)",
                        creature.nickname,
                        creature.stage.short_name(),
                        creature.github.total_commits,
                        creature.xp
                    );
                    self.rename_input = creature.nickname.clone();
                    self.save.creature = Some(creature);
                    self.nickname_input.clear();
                    let _ = persist_save(&self.save);
                    self.sound.play(self.save.sfx_enabled, SfxEvent::Hatch);
                    self.status_msg = Some((msg, false));
                }
                AsyncResult::Synced { snapshot } => {
                    if let Some(c) = self.save.creature.as_mut() {
                        let prev = c.stage.clone();
                        sync_creature_with_github(c, snapshot);
                        let evolved = c.stage != prev;
                        let msg = if evolved {
                            format!("{} EVOLVED to {}!", c.nickname, c.stage.label())
                        } else {
                            format!(
                                "Synced @{}: {} commits · {} XP.",
                                c.github.username, c.github.total_commits, c.xp
                            )
                        };
                        let _ = persist_save(&self.save);
                        self.sound.play(
                            self.save.sfx_enabled,
                            if evolved { SfxEvent::Evolve } else { SfxEvent::Sync },
                        );
                        self.status_msg = Some((msg, false));
                    }
                }
                AsyncResult::Error(e) => {
                    self.sound.play(self.save.sfx_enabled, SfxEvent::Error);
                    self.status_msg = Some((e, true));
                }
            }
        }
    }

    fn apply_rename(&mut self) {
        let trimmed = self.rename_input.trim();
        if trimmed.is_empty() {
            self.status_msg = Some(("Please enter a name for your GitMon.".into(), true));
            return;
        }
        let new_name: String = trimmed.chars().take(28).collect();
        if let Some(c) = self.save.creature.as_mut() {
            c.nickname = new_name.clone();
            self.rename_input = new_name.clone();
            let _ = persist_save(&self.save);
            self.sound.play(self.save.sfx_enabled, SfxEvent::Click);
            self.status_msg = Some((format!("Renamed your GitMon to {}!", new_name), false));
        }
    }
}

impl eframe::App for GitMonApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_async();
        ctx.request_repaint_after(std::time::Duration::from_millis(120));

        let pal = palette_for_theme(&self.save.theme);
        let bob_px = (((ctx.input(|i| i.time) * 2.5).sin() * 3.0).round()) as f32;
        let prev_theme = self.save.theme.clone();

        let win_w = ctx.screen_rect().width();
        let outer_pad = if win_w < 600.0 { 14.0 } else { 24.0 };

        egui::CentralPanel::default()
            .frame(Frame::none().fill(pal.bg).inner_margin(Margin::same(outer_pad)))
            .show(ctx, |ui| {
                // Subtle pastel dot grid background across entire window
                let screen = ui.max_rect();
                let painter = ui.painter();
                let mut y = screen.top() + 8.0;
                while y < screen.bottom() {
                    let mut x = screen.left() + 8.0;
                    while x < screen.right() {
                        painter.rect_filled(
                            Rect::from_min_size(egui::pos2(x, y), Vec2::splat(2.0)),
                            0.0,
                            pal.bg_dot,
                        );
                        x += 22.0;
                    }
                    y += 22.0;
                }

                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let content_w = ui.available_width();
                    let is_narrow = content_w < 660.0;

                    // Top bar
                    ui.horizontal_wrapped(|ui| {
                        let (badge_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(42.0), egui::Sense::hover());
                        ui.painter()
                            .rect_filled(badge_rect, Rounding::same(10.0), pal.surface_tint);
                        ui.painter().rect_stroke(
                            badge_rect,
                            Rounding::same(10.0),
                            Stroke::new(1.5_f32, pal.border_strong),
                        );
                        if let Some(icon_tex) = &self.textures.icon {
                            draw_stage_image(
                                ui.painter(),
                                badge_rect.shrink(4.0),
                                icon_tex,
                                0.0,
                                false,
                                pal.ink,
                            );
                        }

                        ui.add_space(8.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("GITMON")
                                    .family(FontFamily::Monospace)
                                    .size(20.0)
                                    .strong()
                                    .color(pal.ink),
                            );
                            ui.label(
                                RichText::new("Grow your pixel companion with every GitHub commit")
                                    .size(12.0)
                                    .color(pal.ink_muted),
                            );
                        });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            Frame::none()
                                .fill(pal.surface)
                                .stroke(Stroke::new(1.5_f32, pal.border))
                                .rounding(Rounding::same(20.0))
                                .inner_margin(Margin::symmetric(6.0, 4.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        for (t, short, dot_color) in [
                                            (ThemeKind::PastelMint, "Mint", Color32::from_rgb(138, 212, 162)),
                                            (ThemeKind::ButterCream, "Cream", Color32::from_rgb(244, 218, 120)),
                                            (ThemeKind::BlossomPink, "Blossom", Color32::from_rgb(242, 162, 190)),
                                            (ThemeKind::ForestNight, "Night", Color32::from_rgb(29, 44, 34)),
                                        ] {
                                            let selected = self.save.theme == t;
                                            let pill_bg = if selected {
                                                pal.surface_tint
                                            } else {
                                                Color32::TRANSPARENT
                                            };
                                            let pill_stroke = if selected {
                                                Stroke::new(1.5_f32, pal.border_strong)
                                            } else {
                                                Stroke::NONE
                                            };
                                            let resp = Frame::none()
                                                .fill(pill_bg)
                                                .stroke(pill_stroke)
                                                .rounding(Rounding::same(16.0))
                                                .inner_margin(Margin::symmetric(8.0, 4.0))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        let (dot_r, _) = ui.allocate_exact_size(
                                                            Vec2::splat(10.0),
                                                            egui::Sense::hover(),
                                                        );
                                                        ui.painter().circle_filled(
                                                            dot_r.center(),
                                                            5.0,
                                                            dot_color,
                                                        );
                                                        ui.painter().circle_stroke(
                                                            dot_r.center(),
                                                            5.0,
                                                            Stroke::new(1.0_f32, pal.ink_muted),
                                                        );
                                                        ui.label(
                                                            RichText::new(short)
                                                                .size(11.5)
                                                                .strong()
                                                                .color(if selected {
                                                                    pal.ink
                                                                } else {
                                                                    pal.ink_muted
                                                                }),
                                                        );
                                                    });
                                                })
                                                .response
                                                .interact(egui::Sense::click());
                                            if resp.clicked() {
                                                self.save.theme = t;
                                                self.sound.play(self.save.sfx_enabled, SfxEvent::Click);
                                            }
                                        }
                                    });
                                });

                            ui.add_space(6.0);
                            let sfx_bg = if self.save.sfx_enabled {
                                pal.surface_tint
                            } else {
                                pal.surface
                            };
                            let sfx_bd = if self.save.sfx_enabled {
                                pal.border_strong
                            } else {
                                pal.border
                            };
                            let sfx_label = if self.save.sfx_enabled { "SFX: ON" } else { "SFX: OFF" };
                            let sfx_resp = Frame::none()
                                .fill(sfx_bg)
                                .stroke(Stroke::new(1.5_f32, sfx_bd))
                                .rounding(Rounding::same(20.0))
                                .inner_margin(Margin::symmetric(12.0, 6.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(sfx_label)
                                            .family(FontFamily::Monospace)
                                            .size(11.5)
                                            .strong()
                                            .color(if self.save.sfx_enabled {
                                                pal.ink
                                            } else {
                                                pal.ink_muted
                                            }),
                                    );
                                })
                                .response
                                .interact(egui::Sense::click());
                            if sfx_resp.clicked() {
                                self.save.sfx_enabled = !self.save.sfx_enabled;
                                let _ = persist_save(&self.save);
                                self.sound.play(self.save.sfx_enabled, SfxEvent::Click);
                            }
                        });
                    });

                    ui.add_space(18.0);

                    // Status toast
                    if let Some((msg, is_err)) = self.status_msg.clone() {
                        let (bg, bd, fg) = if is_err {
                            (pal.err_bg, pal.err_border, pal.err_ink)
                        } else {
                            (pal.surface_tint, pal.border_strong, pal.ink)
                        };
                        Frame::none()
                            .fill(bg)
                            .stroke(Stroke::new(1.5_f32, bd))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(Margin::symmetric(14.0, 10.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(msg).color(fg).size(13.0));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if pixel_btn(ui, "OK", false, &pal).clicked() {
                                            self.status_msg = None;
                                        }
                                    });
                                });
                            });
                        ui.add_space(14.0);
                    }

                    // Responsive GitHub Profile Input Bar
                    if is_narrow {
                        ui.vertical(|ui| {
                            ui.add_sized(
                                [ui.available_width(), 36.0],
                                egui::TextEdit::singleline(&mut self.github_input)
                                    .hint_text("Paste GitHub link (e.g. https://github.com/octocat)")
                                    .margin(Margin::symmetric(10.0, 8.0)),
                            );
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                let nw = (ui.available_width() - 125.0).max(100.0);
                                ui.add_sized(
                                    [nw, 36.0],
                                    egui::TextEdit::singleline(&mut self.nickname_input)
                                        .hint_text("Name your GitMon")
                                        .margin(Margin::symmetric(10.0, 8.0)),
                                );
                                let label = if self.busy { "LOADING..." } else { "HATCH / LOAD" };
                                if ui
                                    .add_enabled(!self.busy, primary_button_widget(label, &pal))
                                    .clicked()
                                {
                                    self.start_hatch(
                                        self.github_input.clone(),
                                        self.nickname_input.clone(),
                                    );
                                }
                            });
                        });
                    } else {
                        ui.horizontal(|ui| {
                            let avail = ui.available_width();
                            let url_w = (avail - 325.0).max(200.0);
                            ui.add_sized(
                                [url_w, 36.0],
                                egui::TextEdit::singleline(&mut self.github_input)
                                    .hint_text("Paste GitHub link (e.g. https://github.com/octocat)")
                                    .margin(Margin::symmetric(10.0, 8.0)),
                            );
                            ui.add_sized(
                                [165.0, 36.0],
                                egui::TextEdit::singleline(&mut self.nickname_input)
                                    .hint_text("Name your GitMon")
                                    .margin(Margin::symmetric(10.0, 8.0)),
                            );
                            let label = if self.busy { "LOADING..." } else { "HATCH / LOAD" };
                            if ui
                                .add_enabled(!self.busy, primary_button_widget(label, &pal))
                                .clicked()
                            {
                                self.start_hatch(
                                    self.github_input.clone(),
                                    self.nickname_input.clone(),
                                );
                            }
                        });
                    }

                    ui.add_space(20.0);
                    self.render_main(ui, bob_px, &pal, content_w);
                });
            });

        if self.save.theme != prev_theme {
            let new_pal = palette_for_theme(&self.save.theme);
            apply_theme(ctx, &new_pal, matches!(self.save.theme, ThemeKind::ForestNight));
            let _ = persist_save(&self.save);
        }
    }
}

impl GitMonApp {
    fn render_main(&mut self, ui: &mut egui::Ui, bob_px: f32, pal: &Palette, content_w: f32) {
        let Some(active) = self.save.creature.clone() else {
            card_frame(pal.surface, pal).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.add_space(16.0);
                    let egg_size = (content_w * 0.24).clamp(120.0, 190.0);
                    let (egg_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(egg_size), egui::Sense::hover());
                    draw_stage_image(
                        ui.painter(),
                        egg_rect,
                        &self.textures.stages[0],
                        bob_px,
                        false,
                        pal.ink,
                    );
                    ui.add_space(14.0);
                    ui.label(
                        RichText::new("PASTE YOUR GITHUB PROFILE LINK TO HATCH")
                            .family(FontFamily::Monospace)
                            .size(16.0)
                            .strong()
                            .color(pal.ink),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(
                            "Your GitMon grows through 10 evolution stages as you commit more to GitHub.\nUnlock every stage on your coding journey!",
                        )
                        .size(13.0)
                        .color(pal.ink_muted),
                    );
                    ui.add_space(18.0);
                    ui.horizontal_wrapped(|ui| {
                        for (label, url) in [
                            ("Try octocat", "https://github.com/octocat"),
                            ("Try torvalds", "https://github.com/torvalds"),
                            ("Try rust-lang", "https://github.com/rust-lang"),
                        ] {
                            if pixel_btn(ui, label, false, pal).clicked() && !self.busy {
                                self.github_input = url.to_string();
                                self.start_hatch(url.to_string(), self.nickname_input.clone());
                            }
                        }
                    });
                    ui.add_space(16.0);
                });
            });
            return;
        };

        let use_two_cols = content_w >= 720.0;

        if use_two_cols {
            ui.columns(2, |cols| {
                self.render_avatar_panel(&mut cols[0], &active, bob_px, pal);
                self.render_details_panel(&mut cols[1], &active, pal);
            });
        } else {
            self.render_avatar_panel(ui, &active, bob_px, pal);
            ui.add_space(16.0);
            self.render_details_panel(ui, &active, pal);
        }

        ui.add_space(20.0);
        self.render_evolution_path(ui, &active, pal, content_w);
    }

    fn render_avatar_panel(
        &mut self,
        ui: &mut egui::Ui,
        active: &Creature,
        bob_px: f32,
        pal: &Palette,
    ) {
        Frame::none()
            .fill(pal.surface_soft)
            .stroke(Stroke::new(1.5_f32, pal.border_strong))
            .rounding(Rounding::same(16.0))
            .inner_margin(Margin::same(22.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        tag_pill(ui, &active.stage.label(), pal);
                    });

                    ui.add_space(12.0);
                    let sprite_dim = (ui.available_width() * 0.56).clamp(130.0, 240.0);
                    let (sprite_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(sprite_dim), egui::Sense::hover());
                    let tex = &self.textures.stages[active.stage.index()];
                    draw_stage_image(ui.painter(), sprite_rect, tex, bob_px, false, pal.ink);

                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(&active.nickname)
                            .family(FontFamily::Monospace)
                            .size(18.0)
                            .strong()
                            .color(pal.ink),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "LV. {}  ·  {} COMMITS",
                            active.level, active.github.total_commits
                        ))
                        .size(12.0)
                        .color(pal.ink_muted),
                    );

                    ui.add_space(16.0);
                    let (xp_text, pct) = match active.next_stage_xp {
                        Some(next) => (
                            format!("EXP  {} / {}  (Next Evolution)", active.xp, next),
                            (active.xp as f32 / next as f32).clamp(0.0, 1.0),
                        ),
                        None => (format!("EXP  {}  (ULTIMATE FORM)", active.xp), 1.0),
                    };
                    ui.label(RichText::new(xp_text).size(11.0).color(pal.ink_muted));
                    ui.add_space(5.0);
                    let bar_w = (ui.available_width() * 0.85).min(360.0);
                    let (bar_rect, _) =
                        ui.allocate_exact_size(Vec2::new(bar_w, 14.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(bar_rect, Rounding::same(7.0), pal.surface);
                    ui.painter().rect_stroke(
                        bar_rect,
                        Rounding::same(7.0),
                        Stroke::new(1.5_f32, pal.border_strong),
                    );
                    let inner = bar_rect.shrink(3.0);
                    let fill = Rect::from_min_size(
                        inner.min,
                        Vec2::new(inner.width() * pct, inner.height()),
                    );
                    ui.painter().rect_filled(fill, Rounding::same(4.0), pal.accent);
                });
            });
    }

    fn render_details_panel(&mut self, ui: &mut egui::Ui, active: &Creature, pal: &Palette) {
        card_frame(pal.surface, pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("COMPANION DETAILS")
                        .family(FontFamily::Monospace)
                        .size(13.0)
                        .strong()
                        .color(pal.ink),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("@{}", active.github.username))
                            .size(11.0)
                            .color(pal.ink_muted),
                    );
                });
            });

            ui.add_space(12.0);
            ui.label(
                RichText::new("NAME YOUR GITMON")
                    .size(11.0)
                    .strong()
                    .color(pal.ink_muted),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let rw = (ui.available_width() - 92.0).max(100.0);
                ui.add_sized(
                    [rw, 34.0],
                    egui::TextEdit::singleline(&mut self.rename_input)
                        .hint_text("Enter GitMon name")
                        .margin(Margin::symmetric(8.0, 6.0)),
                );
                if pixel_btn(ui, "RENAME", false, pal).clicked() {
                    self.apply_rename();
                }
            });

            ui.add_space(14.0);
            ui.columns(2, |scols| {
                stat_box(&mut scols[0], "HP", active.stats.hp, pal);
                scols[0].add_space(8.0);
                stat_box(&mut scols[0], "SPD", active.stats.spd, pal);

                stat_box(&mut scols[1], "ATK", active.stats.atk, pal);
                scols[1].add_space(8.0);
                stat_box(&mut scols[1], "INT", active.stats.intel, pal);
            });

            ui.add_space(14.0);
            ui.horizontal_wrapped(|ui| {
                tag_pill(ui, &format!("Commits: {}", active.github.total_commits), pal);
                tag_pill(ui, &format!("Repos: {}", active.github.public_repos), pal);
                tag_pill(ui, &format!("Stars: {}", active.github.total_stars), pal);
                tag_pill(ui, &format!("Followers: {}", active.github.followers), pal);
            });

            ui.add_space(16.0);
            let sync_lbl = if self.busy { "SYNCING..." } else { "SYNC COMMITS" };
            if ui
                .add_enabled(!self.busy, primary_button_widget(sync_lbl, pal))
                .clicked()
            {
                self.start_sync(active);
            }
        });
    }

    fn render_evolution_path(
        &self,
        ui: &mut egui::Ui,
        active: &Creature,
        pal: &Palette,
        content_w: f32,
    ) {
        card_frame(pal.surface, pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("EVOLUTION JOURNEY (10 STAGES)")
                        .family(FontFamily::Monospace)
                        .size(13.0)
                        .strong()
                        .color(pal.ink),
                );
                ui.label(
                    RichText::new("— Commit more to unlock every form")
                        .size(12.0)
                        .color(pal.ink_muted),
                );
            });
            ui.add_space(14.0);

            let cols = if content_w >= 880.0 {
                5
            } else if content_w >= 580.0 {
                3
            } else if content_w >= 380.0 {
                2
            } else {
                1
            };

            let stages = EvolutionStage::ALL;
            for chunk in stages.chunks(cols) {
                ui.columns(chunk.len(), |row_cols| {
                    for (idx, st) in chunk.iter().enumerate() {
                        let unlocked = active.stage.tier() >= st.tier();
                        let is_current = active.stage == *st;
                        let bg = if is_current {
                            pal.surface_tint
                        } else if unlocked {
                            pal.surface_soft
                        } else {
                            pal.surface
                        };
                        let bd = if is_current {
                            pal.ink
                        } else if unlocked {
                            pal.border_strong
                        } else {
                            pal.border
                        };

                        Frame::none()
                            .fill(bg)
                            .stroke(Stroke::new(1.5_f32, bd))
                            .rounding(Rounding::same(12.0))
                            .inner_margin(Margin::same(10.0))
                            .show(&mut row_cols[idx], |ui| {
                                ui.set_width(ui.available_width());
                                ui.vertical_centered(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(
                                        Vec2::splat(78.0),
                                        egui::Sense::hover(),
                                    );
                                    let tex = &self.textures.stages[st.index()];
                                    draw_stage_image(
                                        ui.painter(),
                                        rect,
                                        tex,
                                        0.0,
                                        !unlocked,
                                        pal.ink,
                                    );
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(format!("{}. {}", st.tier(), st.short_name()))
                                            .family(FontFamily::Monospace)
                                            .size(12.0)
                                            .strong()
                                            .color(if unlocked { pal.ink } else { pal.ink_muted }),
                                    );
                                    let badge = if is_current {
                                        "CURRENT".to_string()
                                    } else if unlocked {
                                        "UNLOCKED".to_string()
                                    } else {
                                        format!("LOCKED · {} XP", st.unlock_xp())
                                    };
                                    ui.label(
                                        RichText::new(badge)
                                            .size(10.5)
                                            .color(if is_current {
                                                pal.badge_gold
                                            } else {
                                                pal.ink_muted
                                            }),
                                    );
                                });
                            });
                    }
                });
                ui.add_space(10.0);
            }
        });
    }
}

fn apply_theme(ctx: &egui::Context, pal: &Palette, dark: bool) {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.window_fill = pal.bg;
    visuals.panel_fill = pal.bg;
    visuals.widgets.noninteractive.bg_fill = pal.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.5_f32, pal.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.ink);
    visuals.widgets.noninteractive.rounding = Rounding::same(10.0);
    visuals.widgets.inactive.bg_fill = pal.surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.5_f32, pal.border_strong);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.ink);
    visuals.widgets.inactive.rounding = Rounding::same(10.0);
    visuals.widgets.hovered.bg_fill = pal.surface_soft;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.5_f32, pal.ink);
    visuals.widgets.hovered.rounding = Rounding::same(10.0);
    visuals.widgets.active.bg_fill = pal.surface_tint;
    visuals.widgets.active.rounding = Rounding::same(10.0);
    visuals.selection.bg_fill = pal.surface_tint;
    visuals.selection.stroke = Stroke::new(1.5_f32, pal.accent_dark);
    ctx.set_visuals(visuals);
}

fn card_frame(fill: Color32, pal: &Palette) -> Frame {
    Frame::none()
        .fill(fill)
        .stroke(Stroke::new(1.5_f32, pal.border))
        .rounding(Rounding::same(16.0))
        .inner_margin(Margin::same(20.0))
}

fn pixel_btn(ui: &mut egui::Ui, label: &str, primary: bool, pal: &Palette) -> egui::Response {
    let widget = if primary {
        primary_button_widget(label, pal)
    } else {
        egui::Button::new(
            RichText::new(label)
                .family(FontFamily::Monospace)
                .size(12.0)
                .color(pal.ink),
        )
        .fill(pal.surface)
        .stroke(Stroke::new(1.5_f32, pal.border_strong))
        .rounding(Rounding::same(10.0))
        .min_size(Vec2::new(0.0, 34.0))
    };
    ui.add(widget)
}

fn primary_button_widget<'a>(label: &'a str, pal: &Palette) -> egui::Button<'a> {
    egui::Button::new(
        RichText::new(label)
            .family(FontFamily::Monospace)
            .size(12.0)
            .strong()
            .color(pal.accent_ink),
    )
    .fill(pal.accent)
    .stroke(Stroke::new(1.5_f32, pal.accent_dark))
    .rounding(Rounding::same(10.0))
    .min_size(Vec2::new(0.0, 36.0))
}

fn tag_pill(ui: &mut egui::Ui, text: &str, pal: &Palette) {
    Frame::none()
        .fill(pal.surface_soft)
        .stroke(Stroke::new(1.5_f32, pal.border))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).color(pal.ink_muted));
        });
}

fn stat_box(ui: &mut egui::Ui, name: &str, val: u32, pal: &Palette) {
    Frame::none()
        .fill(pal.surface_soft)
        .stroke(Stroke::new(1.5_f32, pal.border))
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(name)
                    .family(FontFamily::Monospace)
                    .size(10.5)
                    .color(pal.ink_muted),
            );
            ui.label(
                RichText::new(val.to_string())
                    .family(FontFamily::Monospace)
                    .size(16.0)
                    .strong()
                    .color(pal.ink),
            );
        });
}
