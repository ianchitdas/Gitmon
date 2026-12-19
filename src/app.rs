use crate::creature::{compute_stats, hatch_creature, level_from_xp, stage_from_xp, sync_creature_with_github};
use crate::github::{fetch_github_snapshot, parse_github_url, GitHubTarget};
use crate::models::{Creature, GitHubSnapshot, SaveData, TradeHistoryEntry, TradeListing};
use crate::sprites::draw_pixel_sprite;
use crate::storage::{load_save, persist_save};
use crate::trade::{export_trade_code, import_trade_code};
use chrono::Utc;
use eframe::egui::{
    self, Align, Color32, FontFamily, Frame, Layout, Margin, RichText, Rounding, ScrollArea, Stroke,
    Vec2,
};
use std::sync::mpsc::{self, Receiver, Sender};

const BG: Color32 = Color32::from_rgb(246, 251, 247);
const BG_DOT: Color32 = Color32::from_rgb(221, 239, 226);
const SURFACE: Color32 = Color32::WHITE;
const SURFACE_SOFT: Color32 = Color32::from_rgb(237, 247, 239);
const SURFACE_MINT: Color32 = Color32::from_rgb(223, 241, 228);
const BORDER: Color32 = Color32::from_rgb(182, 217, 192);
const BORDER_STRONG: Color32 = Color32::from_rgb(110, 173, 132);
const INK: Color32 = Color32::from_rgb(31, 61, 43);
const INK_MUTED: Color32 = Color32::from_rgb(90, 125, 103);
const ACCENT: Color32 = Color32::from_rgb(126, 200, 152);
const ACCENT_DARK: Color32 = Color32::from_rgb(79, 153, 107);
const SHINY_GOLD: Color32 = Color32::from_rgb(230, 200, 110);
const SHINY_BG: Color32 = Color32::from_rgb(255, 249, 223);
const ERR_BG: Color32 = Color32::from_rgb(253, 240, 240);
const ERR_BORDER: Color32 = Color32::from_rgb(217, 124, 124);
const ERR_INK: Color32 = Color32::from_rgb(107, 41, 41);

#[derive(PartialEq, Eq, Clone, Copy)]
enum Tab {
    Lab,
    Dex,
    Trade,
}

enum AsyncResult {
    Hatched {
        snapshot: GitHubSnapshot,
        nickname: String,
    },
    Synced {
        creature_id: String,
        snapshot: GitHubSnapshot,
    },
    Error(String),
}

pub struct GitMonApp {
    save: SaveData,
    tab: Tab,
    github_input: String,
    nickname_input: String,
    export_code: String,
    import_code: String,
    selected_board_offer_id: Option<String>,
    selected_export_id: Option<String>,
    selected_import_offer_id: Option<String>,
    status_msg: Option<(String, bool)>,
    busy: bool,
    rt: tokio::runtime::Runtime,
    http: reqwest::Client,
    tx: Sender<AsyncResult>,
    rx: Receiver<AsyncResult>,
}

impl GitMonApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_pastel_theme(&cc.egui_ctx);
        let save = load_save();
        let active = save
            .active_creature_id
            .clone()
            .or_else(|| save.collection.first().map(|c| c.id.clone()));

        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Failed to create tokio runtime");

        let (tx, rx) = mpsc::channel();

        Self {
            save,
            tab: Tab::Lab,
            github_input: String::new(),
            nickname_input: String::new(),
            export_code: String::new(),
            import_code: String::new(),
            selected_board_offer_id: active.clone(),
            selected_export_id: active,
            selected_import_offer_id: None,
            status_msg: None,
            busy: false,
            rt,
            http: reqwest::Client::new(),
            tx,
            rx,
        }
    }

    fn active_creature(&self) -> Option<&Creature> {
        self.save
            .active_creature_id
            .as_ref()
            .and_then(|id| self.save.collection.iter().find(|c| &c.id == id))
            .or_else(|| self.save.collection.first())
    }

    fn sync_trade_selections(&mut self) {
        let valid = |id: &Option<String>, col: &[Creature]| {
            id.as_ref().is_some_and(|i| col.iter().any(|c| &c.id == i))
        };
        let fallback = self
            .save
            .active_creature_id
            .clone()
            .or_else(|| self.save.collection.first().map(|c| c.id.clone()));

        if !valid(&self.selected_board_offer_id, &self.save.collection) {
            self.selected_board_offer_id = fallback.clone();
        }
        if !valid(&self.selected_export_id, &self.save.collection) {
            self.selected_export_id = fallback;
        }
        if !valid(&self.selected_import_offer_id, &self.save.collection) {
            self.selected_import_offer_id = None;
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
        let creature_id = creature.id.clone();
        let target = GitHubTarget {
            username: creature.github.username.clone(),
            repo: creature.github.target_repo.clone(),
        };
        let tx = self.tx.clone();
        let http = self.http.clone();
        self.rt.spawn(async move {
            match fetch_github_snapshot(&http, &target).await {
                Ok(snapshot) => {
                    let _ = tx.send(AsyncResult::Synced {
                        creature_id,
                        snapshot,
                    });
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
                    if self.save.trainer_name == "Player-1" {
                        self.save.trainer_name = snapshot.username.clone();
                    }
                    let mut creature = hatch_creature(snapshot, &self.save.trainer_name);
                    let nick = nickname.trim();
                    if !nick.is_empty() {
                        creature.nickname = nick.chars().take(28).collect();
                    }
                    let msg = format!(
                        "Hatched {} ({})!",
                        creature.nickname, creature.github.primary_language
                    );
                    let id = creature.id.clone();
                    self.save.collection.insert(0, creature);
                    self.save.active_creature_id = Some(id);
                    self.nickname_input.clear();
                    self.tab = Tab::Lab;
                    self.sync_trade_selections();
                    let _ = persist_save(&self.save);
                    self.status_msg = Some((msg, false));
                }
                AsyncResult::Synced {
                    creature_id,
                    snapshot,
                } => {
                    if let Some(c) = self
                        .save
                        .collection
                        .iter_mut()
                        .find(|c| c.id == creature_id)
                    {
                        let prev = c.stage.clone();
                        sync_creature_with_github(c, snapshot);
                        let evolved = c.stage != prev;
                        let msg = if evolved {
                            format!("{} EVOLVED to {}!", c.nickname, c.stage.label())
                        } else {
                            format!("Synced @{}: {} XP.", c.github.username, c.xp)
                        };
                        let _ = persist_save(&self.save);
                        self.status_msg = Some((msg, false));
                    }
                }
                AsyncResult::Error(e) => {
                    self.status_msg = Some((e, true));
                }
            }
        }
    }

    fn execute_board_trade(&mut self, listing_id: &str) {
        let Some(my_id) = self.selected_board_offer_id.clone() else {
            self.status_msg = Some(("Hatch a creature first to trade.".into(), true));
            return;
        };
        let Some(my_pos) = self.save.collection.iter().position(|c| c.id == my_id) else {
            self.status_msg = Some(("Selected creature not found.".into(), true));
            return;
        };
        let Some(board_pos) = self
            .save
            .trade_board
            .iter()
            .position(|l| l.listing_id == listing_id)
        else {
            return;
        };

        let mut my_creature = self.save.collection.remove(my_pos);
        let mut listing = self.save.trade_board.remove(board_pos);
        let trainer = self.save.trainer_name.clone();
        let partner = listing.trainer_name.clone();

        listing.creature.current_trainer = trainer;
        listing.creature.trade_count = listing.creature.trade_count.saturating_add(1);
        listing.creature.xp = listing.creature.xp.saturating_add(150);
        let (stage, next_xp) = stage_from_xp(listing.creature.xp);
        listing.creature.stage = stage;
        listing.creature.next_stage_xp = next_xp;
        listing.creature.level = level_from_xp(listing.creature.xp);
        listing.creature.stats = compute_stats(
            &listing.creature.github,
            &listing.creature.stage,
            listing.creature.shiny,
        );

        my_creature.current_trainer = partner.clone();
        my_creature.trade_count = my_creature.trade_count.saturating_add(1);

        let received = listing.creature.clone();
        self.save.trade_history.insert(
            0,
            TradeHistoryEntry {
                timestamp: Utc::now().to_rfc3339(),
                sent_name: my_creature.nickname.clone(),
                sent_species: my_creature.species.clone(),
                received_name: received.nickname.clone(),
                received_species: received.species.clone(),
                partner: partner.clone(),
            },
        );
        self.save.trade_board.push(TradeListing {
            listing_id: format!("plaza-{}", my_creature.id),
            trainer_name: partner,
            looking_for: "Open to trade".into(),
            creature: my_creature,
        });

        let msg = format!("Trade complete! Received {} (+150 Trade XP).", received.nickname);
        self.save.active_creature_id = Some(received.id.clone());
        self.save.collection.insert(0, received);
        self.tab = Tab::Lab;
        self.sync_trade_selections();
        let _ = persist_save(&self.save);
        self.status_msg = Some((msg, false));
    }

    fn execute_export(&mut self) {
        let Some(id) = self.selected_export_id.clone() else {
            return;
        };
        if let Some(c) = self.save.collection.iter().find(|c| c.id == id) {
            match export_trade_code(c) {
                Ok(code) => {
                    self.export_code = code;
                    self.status_msg = Some((
                        "Trade code generated! Copy and share it with another developer.".into(),
                        false,
                    ));
                }
                Err(e) => self.status_msg = Some((e, true)),
            }
        }
    }

    fn execute_import(&mut self) {
        let trainer = self.save.trainer_name.clone();
        match import_trade_code(&self.import_code, &trainer) {
            Ok(received) => {
                if let Some(offer_id) = self.selected_import_offer_id.clone() {
                    if let Some(pos) = self.save.collection.iter().position(|c| c.id == offer_id) {
                        let offered = self.save.collection.remove(pos);
                        if let Ok(ret) = export_trade_code(&offered) {
                            self.export_code = ret;
                        }
                        self.save.trade_history.insert(
                            0,
                            TradeHistoryEntry {
                                timestamp: Utc::now().to_rfc3339(),
                                sent_name: offered.nickname,
                                sent_species: offered.species,
                                received_name: received.nickname.clone(),
                                received_species: received.species.clone(),
                                partner: received.original_trainer.clone(),
                            },
                        );
                    }
                }
                let msg = format!("Received {} (+150 Trade XP)!", received.nickname);
                self.save.active_creature_id = Some(received.id.clone());
                self.save.collection.insert(0, received);
                self.import_code.clear();
                self.tab = Tab::Lab;
                self.sync_trade_selections();
                let _ = persist_save(&self.save);
                self.status_msg = Some((msg, false));
            }
            Err(e) => self.status_msg = Some((e, true)),
        }
    }
}

impl eframe::App for GitMonApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_async();
        ctx.request_repaint_after(std::time::Duration::from_millis(200));

        let bob_px = (((ctx.input(|i| i.time) * 2.5).sin() * 3.0).round()) as f32;

        egui::CentralPanel::default()
            .frame(Frame::none().fill(BG).inner_margin(Margin::same(28.0)))
            .show(ctx, |ui| {
                // Subtle pastel dot grid background
                let screen = ui.max_rect();
                let painter = ui.painter();
                let mut y = screen.top() + 8.0;
                while y < screen.bottom() {
                    let mut x = screen.left() + 8.0;
                    while x < screen.right() {
                        painter.rect_filled(
                            egui::Rect::from_min_size(egui::pos2(x, y), Vec2::splat(2.0)),
                            0.0,
                            BG_DOT,
                        );
                        x += 22.0;
                    }
                    y += 22.0;
                }

                ScrollArea::vertical().show(ui, |ui| {
                    ui.set_max_width(920.0);

                    // Top bar
                    ui.horizontal(|ui| {
                        let (badge_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(42.0), egui::Sense::hover());
                        ui.painter()
                            .rect_filled(badge_rect, Rounding::ZERO, SURFACE_MINT);
                        ui.painter().rect_stroke(
                            badge_rect,
                            Rounding::ZERO,
                            Stroke::new(2.0, BORDER_STRONG),
                        );
                        draw_pixel_sprite(
                            ui.painter(),
                            badge_rect.shrink(4.0),
                            Some(&crate::models::Species::Ferrisaur),
                            2,
                            false,
                            0.0,
                        );

                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("GITMON")
                                    .family(FontFamily::Monospace)
                                    .size(20.0)
                                    .strong()
                                    .color(INK),
                            );
                            ui.label(
                                RichText::new(
                                    "Hatch & evolve pixel creatures from your GitHub journey",
                                )
                                .size(12.0)
                                .color(INK_MUTED),
                            );
                        });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if tab_button(ui, "TRADE", self.tab == Tab::Trade) {
                                self.tab = Tab::Trade;
                            }
                            ui.add_space(6.0);
                            let dex_label = format!("DEX ({})", self.save.collection.len());
                            if tab_button(ui, &dex_label, self.tab == Tab::Dex) {
                                self.tab = Tab::Dex;
                            }
                            ui.add_space(6.0);
                            if tab_button(ui, "LAB", self.tab == Tab::Lab) {
                                self.tab = Tab::Lab;
                            }
                        });
                    });

                    ui.add_space(22.0);

                    // Toast / Status banner
                    if let Some((msg, is_err)) = self.status_msg.clone() {
                        let (bg, bd, fg) = if is_err {
                            (ERR_BG, ERR_BORDER, ERR_INK)
                        } else {
                            (SURFACE_MINT, BORDER_STRONG, INK)
                        };
                        Frame::none()
                            .fill(bg)
                            .stroke(Stroke::new(2.0, bd))
                            .inner_margin(Margin::symmetric(14.0, 10.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(msg).color(fg).size(13.0));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if pixel_btn(ui, "OK", false).clicked() {
                                            self.status_msg = None;
                                        }
                                    });
                                });
                            });
                        ui.add_space(16.0);
                    }

                    // GitHub Hatch Input Bar
                    ui.horizontal(|ui| {
                        let input_w = (ui.available_width() - 320.0).max(200.0);
                        ui.add_sized(
                            [input_w, 36.0],
                            egui::TextEdit::singleline(&mut self.github_input)
                                .hint_text("Paste GitHub link (e.g. https://github.com/rust-lang)")
                                .margin(Margin::symmetric(10.0, 8.0)),
                        );
                        ui.add_sized(
                            [160.0, 36.0],
                            egui::TextEdit::singleline(&mut self.nickname_input)
                                .hint_text("Nickname (optional)")
                                .margin(Margin::symmetric(10.0, 8.0)),
                        );
                        let label = if self.busy { "HATCHING..." } else { "HATCH EGG" };
                        if ui
                            .add_enabled(!self.busy, primary_button_widget(label))
                            .clicked()
                        {
                            self.start_hatch(
                                self.github_input.clone(),
                                self.nickname_input.clone(),
                            );
                        }
                    });

                    ui.add_space(24.0);

                    match self.tab {
                        Tab::Lab => self.render_lab(ui, bob_px),
                        Tab::Dex => self.render_dex(ui),
                        Tab::Trade => self.render_trade(ui),
                    }
                });
            });
    }
}

impl GitMonApp {
    fn render_lab(&mut self, ui: &mut egui::Ui, bob_px: f32) {
        let Some(active) = self.active_creature().cloned() else {
            card_frame(SURFACE).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(20.0);
                    let (egg_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(136.0), egui::Sense::hover());
                    draw_pixel_sprite(ui.painter(), egg_rect, None, 1, false, bob_px);
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("INSERT GITHUB LINK TO HATCH")
                            .family(FontFamily::Monospace)
                            .size(16.0)
                            .strong()
                            .color(INK),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(
                            "Different programming languages produce different species.\nYour repos, stars, followers, and languages power your GitMon's evolution.",
                        )
                        .size(13.0)
                        .color(INK_MUTED),
                    );
                    ui.add_space(18.0);
                    ui.horizontal(|ui| {
                        ui.add_space((ui.available_width() - 360.0).max(0.0) / 2.0);
                        for (label, url) in [
                            ("Try rust-lang", "https://github.com/rust-lang"),
                            ("Try python", "https://github.com/python"),
                            ("Try vuejs", "https://github.com/vuejs"),
                        ] {
                            if pixel_btn(ui, label, false).clicked() && !self.busy {
                                self.github_input = url.to_string();
                                self.start_hatch(url.to_string(), String::new());
                            }
                            ui.add_space(6.0);
                        }
                    });
                    ui.add_space(20.0);
                });
            });
            return;
        };

        ui.columns(2, |cols| {
            // Left: Arcade Sprite Screen
            Frame::none()
                .fill(SURFACE_SOFT)
                .stroke(Stroke::new(2.0, BORDER_STRONG))
                .inner_margin(Margin::same(24.0))
                .show(&mut cols[0], |ui| {
                    ui.vertical_centered(|ui| {
                        ui.horizontal(|ui| {
                            tag_pill(ui, active.stage.label());
                            if active.shiny {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    Frame::none()
                                        .fill(SHINY_BG)
                                        .stroke(Stroke::new(2.0, SHINY_GOLD))
                                        .inner_margin(Margin::symmetric(8.0, 3.0))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new("★ SHINY")
                                                    .size(11.0)
                                                    .strong()
                                                    .color(Color32::from_rgb(124, 98, 22)),
                                            );
                                        });
                                });
                            }
                        });

                        ui.add_space(16.0);
                        let (sprite_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(168.0), egui::Sense::hover());
                        draw_pixel_sprite(
                            ui.painter(),
                            sprite_rect,
                            Some(&active.species),
                            active.stage.tier(),
                            active.shiny,
                            bob_px,
                        );

                        ui.add_space(16.0);
                        ui.label(
                            RichText::new(&active.nickname)
                                .family(FontFamily::Monospace)
                                .size(17.0)
                                .strong()
                                .color(INK),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "LV. {}  ·  {}  ·  {}",
                                active.level,
                                active.species.display_name().to_uppercase(),
                                active.species.element_type()
                            ))
                            .size(12.0)
                            .color(INK_MUTED),
                        );

                        ui.add_space(18.0);
                        let (xp_text, pct) = match active.next_stage_xp {
                            Some(next) => (
                                format!("EXP  {} / {}", active.xp, next),
                                (active.xp as f32 / next as f32).clamp(0.0, 1.0),
                            ),
                            None => (format!("EXP  {} (MAX STAGE)", active.xp), 1.0),
                        };
                        ui.label(RichText::new(xp_text).size(11.0).color(INK_MUTED));
                        ui.add_space(4.0);
                        let (bar_rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width().min(280.0), 14.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(bar_rect, Rounding::ZERO, SURFACE);
                        ui.painter().rect_stroke(
                            bar_rect,
                            Rounding::ZERO,
                            Stroke::new(2.0, BORDER_STRONG),
                        );
                        let inner = bar_rect.shrink(3.0);
                        let fill = Rect::from_min_size(
                            inner.min,
                            Vec2::new(inner.width() * pct, inner.height()),
                        );
                        ui.painter().rect_filled(fill, Rounding::ZERO, ACCENT);
                    });
                });

            // Right: Species Data & Actions
            card_frame(SURFACE).show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} DATA",
                            active.species.display_name().to_uppercase()
                        ))
                        .family(FontFamily::Monospace)
                        .size(13.0)
                        .strong()
                        .color(INK),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let ot = if active.trade_count > 0 {
                            format!("OT: @{} · TRADED ×{}", active.original_trainer, active.trade_count)
                        } else {
                            format!("OT: @{}", active.original_trainer)
                        };
                        ui.label(RichText::new(ot).size(11.0).color(INK_MUTED));
                    });
                });

                ui.add_space(12.0);
                Frame::none()
                    .fill(SURFACE_SOFT)
                    .stroke(Stroke::new(1.5, BORDER_STRONG))
                    .inner_margin(Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(active.species.lore())
                                .size(12.5)
                                .color(INK),
                        );
                    });

                ui.add_space(14.0);
                ui.columns(2, |scols| {
                    stat_box(&mut scols[0], "HP", active.stats.hp);
                    scols[0].add_space(8.0);
                    stat_box(&mut scols[0], "SPD", active.stats.spd);

                    stat_box(&mut scols[1], "ATK", active.stats.atk);
                    scols[1].add_space(8.0);
                    stat_box(&mut scols[1], "INT", active.stats.intel);
                });

                ui.add_space(14.0);
                ui.horizontal_wrapped(|ui| {
                    if let Some(repo) = &active.github.target_repo {
                        tag_pill(ui, &format!("Repo: {}", repo));
                    }
                    tag_pill(ui, &format!("Lang: {}", active.github.primary_language));
                    tag_pill(ui, &format!("Repos: {}", active.github.public_repos));
                    tag_pill(ui, &format!("Stars: {}", active.github.total_stars));
                    tag_pill(ui, &format!("Followers: {}", active.github.followers));
                });

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    let sync_lbl = if self.busy { "SYNCING..." } else { "SYNC & EVOLVE" };
                    if ui
                        .add_enabled(!self.busy, primary_button_widget(sync_lbl))
                        .clicked()
                    {
                        self.start_sync(&active);
                    }
                    ui.add_space(6.0);
                    if pixel_btn(ui, "TRADE THIS", false).clicked() {
                        self.selected_board_offer_id = Some(active.id.clone());
                        self.selected_export_id = Some(active.id.clone());
                        self.tab = Tab::Trade;
                    }
                });
            });
        });
    }

    fn render_dex(&mut self, ui: &mut egui::Ui) {
        card_frame(SURFACE).show(ui, |ui| {
            ui.label(
                RichText::new("YOUR GITMON DEX")
                    .family(FontFamily::Monospace)
                    .size(14.0)
                    .strong()
                    .color(INK),
            );
            ui.label(
                RichText::new("Click any creature to set it as your active companion.")
                    .size(12.0)
                    .color(INK_MUTED),
            );
            ui.add_space(16.0);

            if self.save.collection.is_empty() {
                ui.label(
                    RichText::new("No GitMons hatched yet. Paste a GitHub link above!")
                        .size(13.0)
                        .color(INK_MUTED),
                );
                return;
            }

            let active_id = self.active_creature().map(|c| c.id.clone());
            let mut clicked_id = None;

            let col = self.save.collection.clone();
            for chunk in col.chunks(3) {
                ui.columns(3, |cols| {
                    for (idx, c) in chunk.iter().enumerate() {
                        let is_active = active_id.as_ref() == Some(&c.id);
                        let bg = if is_active { SURFACE_SOFT } else { SURFACE };
                        let bd = if is_active { INK } else { BORDER };

                        let resp = Frame::none()
                            .fill(bg)
                            .stroke(Stroke::new(2.0, bd))
                            .inner_margin(Margin::same(14.0))
                            .show(&mut cols[idx], |ui| {
                                ui.vertical_centered(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(
                                        Vec2::splat(76.0),
                                        egui::Sense::hover(),
                                    );
                                    draw_pixel_sprite(
                                        ui.painter(),
                                        rect,
                                        Some(&c.species),
                                        c.stage.tier(),
                                        c.shiny,
                                        0.0,
                                    );
                                    ui.add_space(8.0);
                                    let name = if c.shiny {
                                        format!("★ {}", c.nickname)
                                    } else {
                                        c.nickname.clone()
                                    };
                                    ui.label(
                                        RichText::new(name)
                                            .family(FontFamily::Monospace)
                                            .size(12.5)
                                            .strong()
                                            .color(INK),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "LV.{} {} · {}",
                                            c.level,
                                            c.species.display_name(),
                                            c.github.primary_language
                                        ))
                                        .size(11.0)
                                        .color(INK_MUTED),
                                    );
                                });
                            })
                            .response
                            .interact(egui::Sense::click());

                        if resp.clicked() {
                            clicked_id = Some(c.id.clone());
                        }
                    }
                });
                ui.add_space(12.0);
            }

            if let Some(id) = clicked_id {
                self.save.active_creature_id = Some(id);
                let _ = persist_save(&self.save);
                self.tab = Tab::Lab;
            }
        });
    }

    fn render_trade(&mut self, ui: &mut egui::Ui) {
        let mut board_trade_target: Option<String> = None;
        let mut do_export = false;
        let mut do_import = false;

        ui.columns(2, |cols| {
            // Left: Developer Trade Plaza
            card_frame(SURFACE).show(&mut cols[0], |ui| {
                ui.label(
                    RichText::new("TRADE PLAZA (+150 TRADE XP)")
                        .family(FontFamily::Monospace)
                        .size(13.0)
                        .strong()
                        .color(INK),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Select one of your GitMons to swap 1-for-1:")
                        .size(12.0)
                        .color(INK_MUTED),
                );
                ui.add_space(10.0);

                creature_combo(
                    ui,
                    "board-offer-combo",
                    &self.save.collection,
                    &mut self.selected_board_offer_id,
                    None,
                );
                ui.add_space(14.0);

                let listings = self.save.trade_board.clone();
                let has_creatures = !self.save.collection.is_empty();
                for listing in listings {
                    Frame::none()
                        .fill(SURFACE_SOFT)
                        .stroke(Stroke::new(2.0, BORDER))
                        .inner_margin(Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::splat(44.0),
                                    egui::Sense::hover(),
                                );
                                draw_pixel_sprite(
                                    ui.painter(),
                                    rect,
                                    Some(&listing.creature.species),
                                    listing.creature.stage.tier(),
                                    listing.creature.shiny,
                                    0.0,
                                );
                                ui.vertical(|ui| {
                                    let title = format!(
                                        "{}{} (LV.{})",
                                        if listing.creature.shiny { "★ " } else { "" },
                                        listing.creature.nickname,
                                        listing.creature.level
                                    );
                                    ui.label(RichText::new(title).size(12.5).strong().color(INK));
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · @{} · Wants: {}",
                                            listing.creature.species.display_name(),
                                            listing.trainer_name,
                                            listing.looking_for
                                        ))
                                        .size(11.0)
                                        .color(INK_MUTED),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui
                                        .add_enabled(has_creatures, primary_button_widget("SWAP"))
                                        .clicked()
                                    {
                                        board_trade_target = Some(listing.listing_id.clone());
                                    }
                                });
                            });
                        });
                    ui.add_space(8.0);
                }
            });

            // Right: P2P Trade Code
            card_frame(SURFACE).show(&mut cols[1], |ui| {
                ui.label(
                    RichText::new("P2P TRADE CODE")
                        .family(FontFamily::Monospace)
                        .size(13.0)
                        .strong()
                        .color(INK),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("1. Export your creature as a ticket to share:")
                        .size(12.0)
                        .color(INK_MUTED),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    creature_combo(
                        ui,
                        "export-combo",
                        &self.save.collection,
                        &mut self.selected_export_id,
                        None,
                    );
                    if pixel_btn(ui, "EXPORT", false).clicked() {
                        do_export = true;
                    }
                });
                ui.add_space(6.0);
                ui.add_sized(
                    [ui.available_width(), 64.0],
                    egui::TextEdit::multiline(&mut self.export_code)
                        .hint_text("GITMON1:..."),
                );

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(10.0);

                ui.label(
                    RichText::new("2. Paste a friend's GITMON1:... code to receive:")
                        .size(12.0)
                        .color(INK_MUTED),
                );
                ui.add_space(6.0);
                creature_combo(
                    ui,
                    "import-offer-combo",
                    &self.save.collection,
                    &mut self.selected_import_offer_id,
                    Some("-- Receive only (no creature sent) --"),
                );
                ui.add_space(6.0);
                ui.add_sized(
                    [ui.available_width(), 64.0],
                    egui::TextEdit::multiline(&mut self.import_code)
                        .hint_text("Paste GITMON1:... code here"),
                );
                ui.add_space(8.0);
                if ui.add(primary_button_widget("RECEIVE CREATURE")).clicked() {
                    do_import = true;
                }

                if !self.save.trade_history.is_empty() {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("RECENT TRADES")
                            .size(11.0)
                            .strong()
                            .color(INK_MUTED),
                    );
                    ui.add_space(6.0);
                    for h in self.save.trade_history.iter().take(4) {
                        tag_pill(
                            ui,
                            &format!(
                                "{} -> {} (@{})",
                                h.sent_name, h.received_name, h.partner
                            ),
                        );
                        ui.add_space(4.0);
                    }
                }
            });
        });

        if let Some(id) = board_trade_target {
            self.execute_board_trade(&id);
        }
        if do_export {
            self.execute_export();
        }
        if do_import {
            self.execute_import();
        }
    }
}

fn apply_pastel_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.window_fill = BG;
    visuals.panel_fill = BG;
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.5, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK);
    visuals.widgets.noninteractive.rounding = Rounding::ZERO;
    visuals.widgets.inactive.bg_fill = SURFACE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(2.0, BORDER_STRONG);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, INK);
    visuals.widgets.inactive.rounding = Rounding::ZERO;
    visuals.widgets.hovered.bg_fill = SURFACE_SOFT;
    visuals.widgets.hovered.bg_stroke = Stroke::new(2.0, INK);
    visuals.widgets.hovered.rounding = Rounding::ZERO;
    visuals.widgets.active.bg_fill = SURFACE_MINT;
    visuals.widgets.active.rounding = Rounding::ZERO;
    visuals.selection.bg_fill = SURFACE_MINT;
    visuals.selection.stroke = Stroke::new(1.5, ACCENT_DARK);
    ctx.set_visuals(visuals);
}

fn card_frame(fill: Color32) -> Frame {
    Frame::none()
        .fill(fill)
        .stroke(Stroke::new(2.0, BORDER))
        .inner_margin(Margin::same(22.0))
}

fn tab_button(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let (bg, bd) = if active {
        (SURFACE_MINT, INK)
    } else {
        (SURFACE, BORDER_STRONG)
    };
    let btn = egui::Button::new(
        RichText::new(label)
            .family(FontFamily::Monospace)
            .size(12.0)
            .strong()
            .color(INK),
    )
    .fill(bg)
    .stroke(Stroke::new(2.0, bd))
    .rounding(Rounding::ZERO)
    .min_size(Vec2::new(68.0, 32.0));
    ui.add(btn).clicked()
}

fn pixel_btn(ui: &mut egui::Ui, label: &str, primary: bool) -> egui::Response {
    let widget = if primary {
        primary_button_widget(label)
    } else {
        egui::Button::new(
            RichText::new(label)
                .family(FontFamily::Monospace)
                .size(12.0)
                .color(INK),
        )
        .fill(SURFACE)
        .stroke(Stroke::new(2.0, BORDER_STRONG))
        .rounding(Rounding::ZERO)
        .min_size(Vec2::new(0.0, 34.0))
    };
    ui.add(widget)
}

fn primary_button_widget(label: &str) -> egui::Button<'_> {
    egui::Button::new(
        RichText::new(label)
            .family(FontFamily::Monospace)
            .size(12.0)
            .strong()
            .color(Color32::from_rgb(19, 44, 29)),
    )
    .fill(ACCENT)
    .stroke(Stroke::new(2.0, ACCENT_DARK))
    .rounding(Rounding::ZERO)
    .min_size(Vec2::new(0.0, 36.0))
}

fn tag_pill(ui: &mut egui::Ui, text: &str) {
    Frame::none()
        .fill(SURFACE_SOFT)
        .stroke(Stroke::new(1.5, BORDER))
        .inner_margin(Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).color(INK_MUTED));
        });
}

fn stat_box(ui: &mut egui::Ui, name: &str, val: u32) {
    Frame::none()
        .fill(SURFACE_SOFT)
        .stroke(Stroke::new(2.0, BORDER))
        .inner_margin(Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(name)
                    .family(FontFamily::Monospace)
                    .size(10.5)
                    .color(INK_MUTED),
            );
            ui.label(
                RichText::new(val.to_string())
                    .family(FontFamily::Monospace)
                    .size(16.0)
                    .strong()
                    .color(INK),
            );
        });
}

fn creature_combo(
    ui: &mut egui::Ui,
    id: &str,
    col: &[Creature],
    selected: &mut Option<String>,
    none_label: Option<&str>,
) {
    let current_text = match selected.as_ref().and_then(|s| col.iter().find(|c| &c.id == s)) {
        Some(c) => format!("{} (LV.{})", c.nickname, c.level),
        None => none_label
            .unwrap_or(if col.is_empty() {
                "No creatures yet"
            } else {
                "Select creature"
            })
            .to_string(),
    };

    egui::ComboBox::from_id_salt(id)
        .selected_text(current_text)
        .width(240.0)
        .show_ui(ui, |ui| {
            if let Some(lbl) = none_label {
                ui.selectable_value(selected, None, lbl);
            }
            for c in col {
                ui.selectable_value(
                    selected,
                    Some(c.id.clone()),
                    format!("{} (LV.{} {})", c.nickname, c.level, c.species.display_name()),
                );
            }
        });
}

use eframe::egui::Rect;
