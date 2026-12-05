#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod files;
mod pbix;
mod ribbon;
mod sim;
mod visuals;

use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use ribbon::{Command, Engine, RibbonMap};
use sim::{Selection, Sim, THEMES};

const TITLE_BG: Color32 = Color32::from_rgb(0x25, 0x2A, 0x33);
const RIBBON_BG: Color32 = Color32::from_rgb(0xF7, 0xF7, 0xF8);
const CANVAS_BG: Color32 = Color32::from_rgb(0xE9, 0xEA, 0xEC);
const ACCENT: Color32 = Color32::from_rgb(0x1F, 0x6F, 0xC5);
const CONTEXT: Color32 = Color32::from_rgb(0x9B, 0x4D, 0xCA);
const TEXT: Color32 = Color32::from_rgb(0x25, 0x25, 0x25);
const MUTED: Color32 = Color32::from_rgb(0x6B, 0x6F, 0x76);

struct App {
    map: RibbonMap,
    sim: Sim,
    active_tab: String,
    inspected: Option<String>,
    open_menu: Option<(String, Rect)>,
    last_result: String,
    frames: u32,
    screenshot: Option<String>,
    screenshot_requested: bool,
    last_selection: Selection,
    view: View,
    lab: visuals::VisualLab,
    files: files::FileLab,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Ribbon,
    Visuals,
    Files,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<String>, view: Option<String>, open: Option<String>) -> Self {
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = Color32::WHITE;
        visuals.window_fill = Color32::WHITE;
        cc.egui_ctx.set_visuals(visuals);
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(6.0, 4.0);
        cc.egui_ctx.set_style(style);
        let mut app = Self {
            map: ribbon::load(),
            sim: Sim::new(),
            active_tab: "home".into(),
            inspected: Some("getDataSplitButton".into()),
            open_menu: None,
            last_result: "Clique num botão da ribbon: ele é executado no modelo simulado e o inspetor mostra a cadeia handler -> ponte -> .NET -> motor.".into(),
            frames: 0,
            screenshot,
            screenshot_requested: false,
            last_selection: Selection::None,
            view: View::Ribbon,
            lab: visuals::VisualLab::new(),
            files: files::FileLab::new(),
        };
        if let Some(p) = open {
            app.files.open(&p, &mut app.sim, &mut app.lab);
            app.view = match view.as_deref() {
                Some("ribbon") => View::Ribbon,
                Some("visuals") => View::Visuals,
                _ => View::Files,
            };
            return app;
        }
        // Start with a measure selected so a contextual tab is visible, like a working session.
        if app.screenshot.is_some() {
            app.sim.selection = Selection::Table(0);
            app.sim.execute("newMeasure", "New measure", "Tabular");
            app.inspected = Some("newMeasure".into());
            app.active_tab = "home".into();
            app.last_result = app.sim.log.last().map(|l| l.result.clone()).unwrap_or_default();
            app.last_selection = app.sim.selection;
        }
        if view.as_deref() == Some("visuals") || (app.screenshot.is_some() && view.is_none()) {
            app.view = View::Visuals;
            app.prefill_visual_demo();
        }
        app
    }

    /// A worked example: Region on the axis, Category in the legend, Amount as the value.
    fn prefill_visual_demo(&mut self) {
        let fields = visuals::VisualLab::fields(&self.sim);
        let pick = |n: &str| fields.iter().find(|f| f.name == n).cloned();
        let fill = |lab: &mut visuals::VisualLab, pairs: &[(&str, &str)]| {
            let roles = lab.visual().roles.clone();
            for (role, field) in pairs {
                if let (Some(r), Some(f)) = (roles.iter().find(|r| r.name == *role), pick(field)) {
                    lab.drop_into(r, f);
                }
            }
        };
        let fill_any = |lab: &mut visuals::VisualLab, names: &[&str]| {
            for n in names {
                let roles = lab.visual().roles.clone();
                if let (Some(f), true) = (pick(n), true) {
                    if let Some(r) = roles.iter().find(|r| visuals::accepts(r, &f).is_ok()) {
                        lab.drop_into(r, f);
                    }
                }
            }
        };
        // The report page already has three visuals: fill them in place.
        self.lab.sync_in(&self.sim);
        self.lab.select(Some(0));
        fill(&mut self.lab, &[("Category", "Region"), ("Series", "Category"), ("Y", "Amount")]);
        if let Some(c) = self.lab.sel.and_then(|i| self.lab.containers.get_mut(i)) {
            c.objects.entry("labels".into()).or_default().insert("show".into(), visuals::PropVal::Bool(true));
        }
        self.lab.select(Some(1));
        fill_any(&mut self.lab, &["Amount"]);
        self.lab.select(Some(2));
        fill_any(&mut self.lab, &["Region", "Amount"]);
        // Insert > New visual: an empty stacked column chart in free space, then converted to a line chart
        self.lab.insert_visual(None);
        fill(&mut self.lab, &[("Category", "Date"), ("Y", "Amount")]);
        if let Some(i) = self.lab.cat.visuals.iter().position(|v| v.id == "lineChart") {
            self.lab.pick_visual_type(i);
        }
        self.lab.select(Some(0));
        self.lab.sync_out(&mut self.sim);
    }

    fn engine_of(&self, id: &str) -> Engine {
        ribbon::find(&self.map, id).map(|(_, _, c)| Engine::of(&c.engine)).unwrap_or(Engine::Other)
    }

    fn click(&mut self, cmd: &Command) {
        self.inspected = Some(cmd.id.clone());
        if cmd.is_container() {
            return;
        }
        self.last_result = self.sim.execute(&cmd.id, &cmd.label, &cmd.engine);
        // Insert > New visual goes to the report canvas: an empty column chart, created and selected.
        // (sim.add_visual put an unplaced stacked column chart on the page; the canvas places it in free space)
    }

    fn auto_select_context_tab(&mut self) {
        if self.sim.selection == self.last_selection {
            return;
        }
        self.last_selection = self.sim.selection;
        let target = match self.sim.selection {
            Selection::Table(_) => Some("tableTools"),
            Selection::Column(..) => Some("columnTools"),
            Selection::Measure(..) => Some("measureTools"),
            Selection::Visual(_) => None,
            Selection::None => None,
        };
        if let Some(t) = target {
            self.active_tab = t.into();
        }
        if !self.sim.tab_visible(&self.active_tab) {
            self.active_tab = "home".into();
        }
    }

    // ---------------- title bar ----------------
    fn title_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.add_space(8.0);
            let (r, _) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
            ui.painter().rect_filled(r, 3.0, Color32::from_rgb(0xF2, 0xC8, 0x11));
            for (i, h) in [0.45f32, 0.7, 0.95].iter().enumerate() {
                let x = r.left() + 4.0 + i as f32 * 4.0;
                ui.painter().rect_filled(Rect::from_min_max(Pos2::new(x, r.bottom() - 3.0 - 12.0 * h), Pos2::new(x + 2.5, r.bottom() - 3.0)), 0.0, TITLE_BG);
            }
            for (id, glyph, tip) in [("save", "Salvar", "Salvar"), ("undo", "Desfazer", "Desfazer"), ("redo", "Refazer", "Refazer")] {
                let enabled = self.sim.enabled(id);
                let b = ui.add_enabled(enabled, egui::Button::new(egui::RichText::new(glyph).color(Color32::WHITE).size(12.0)).frame(false)).on_hover_text(tip);
                if b.clicked() {
                    if let Some((_, _, c)) = ribbon::find(&self.map, id) {
                        let c = c.clone();
                        self.click(&c);
                    } else {
                        self.inspected = None;
                        self.last_result = self.sim.execute(id, tip, "Report clipboard / undo stack");
                    }
                }
            }
            ui.add_space(12.0);
            for (v, label) in [(View::Ribbon, "Ribbon"), (View::Visuals, "Visuais · lote 1"), (View::Files, "Arquivos .pbix/.pbit")] {
                let on = self.view == v;
                let b = egui::Button::new(egui::RichText::new(label).size(12.0).color(if on { Color32::WHITE } else { Color32::from_rgb(0xC8, 0xCD, 0xD4) }))
                    .fill(if on { ACCENT } else { Color32::from_rgb(0x34, 0x3A, 0x45) })
                    .corner_radius(3.0);
                if ui.add(b).clicked() {
                    self.view = v;
                }
            }
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Open BI · Ribbon Explorer — relatório simulado").color(Color32::from_rgb(0xDD, 0xE1, 0xE6)).size(13.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(10.0);
                let n: usize = self.map.tabs.iter().map(|t| t.groups.iter().map(|g| count(&g.commands)).sum::<usize>()).sum();
                ui.label(egui::RichText::new(format!("{} abas · {} comandos mapeados", self.map.tabs.len(), n)).color(Color32::from_rgb(0xAA, 0xB0, 0xB8)).size(12.0));
            });
        });
    }

    // ---------------- tab strip ----------------
    fn tab_strip(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            let file = ui.add(egui::Button::new(egui::RichText::new("File").color(Color32::WHITE).size(13.0)).fill(ACCENT).corner_radius(2.0).min_size(Vec2::new(52.0, 26.0)));
            if file.clicked() {
                self.last_result = "Menu Arquivo (backstage): FileMenuHostService / comandos File.* (Open, SaveAs, Publish)".into();
            }
            ui.add_space(4.0);
            let tabs: Vec<(String, String, bool)> = self.map.tabs.iter().filter(|t| self.sim.tab_visible(&t.id)).map(|t| (t.id.clone(), t.title.clone(), t.kind == "contextual")).collect();
            for (id, title, contextual) in tabs {
                let active = self.active_tab == id;
                let font = FontId::proportional(13.5);
                let galley = ui.painter().layout_no_wrap(title.clone(), font.clone(), TEXT);
                let size = Vec2::new(galley.size().x + 22.0, 30.0);
                let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
                let p = ui.painter();
                if contextual {
                    p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), 3.0)), 0.0, CONTEXT);
                    p.rect_filled(rect.shrink2(Vec2::new(0.0, 3.0)).translate(Vec2::new(0.0, 1.5)), 0.0, CONTEXT.gamma_multiply(0.08));
                }
                if resp.hovered() && !active {
                    p.rect_filled(rect.shrink(2.0), 3.0, Color32::from_gray(232));
                }
                let color = if contextual { CONTEXT } else if active { ACCENT } else { TEXT };
                p.text(rect.center(), Align2::CENTER_CENTER, &title, font, color);
                if active {
                    let r = Rect::from_min_max(Pos2::new(rect.left() + 8.0, rect.bottom() - 3.0), Pos2::new(rect.right() - 8.0, rect.bottom()));
                    p.rect_filled(r, 1.5, if contextual { CONTEXT } else { ACCENT });
                }
                if resp.clicked() {
                    self.active_tab = id.clone();
                    self.open_menu = None;
                }
            }
        });
    }

    // ---------------- ribbon body ----------------
    fn ribbon_body(&mut self, ui: &mut egui::Ui) {
        let Some(tab) = self.map.tabs.iter().find(|t| t.id == self.active_tab).cloned() else { return };
        egui::ScrollArea::horizontal().id_salt("ribbon_scroll").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                for g in &tab.groups {
                    let top = ui.cursor().min;
                    let resp = ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for c in &g.commands {
                                self.ribbon_button(ui, c);
                            }
                        });
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(&g.title).size(11.0).color(MUTED));
                    });
                    let r = resp.response.rect;
                    let x = r.right() + 5.0;
                    ui.painter().line_segment([Pos2::new(x, top.y + 6.0), Pos2::new(x, r.bottom() - 2.0)], Stroke::new(1.0, Color32::from_gray(215)));
                    ui.add_space(10.0);
                }
            });
        });
    }

    fn ribbon_button(&mut self, ui: &mut egui::Ui, c: &Command) {
        let engine = Engine::of(&c.engine);
        let enabled = self.sim.enabled(&c.id);
        let toggled = self.toggle_state(&c.id);
        let width = 66.0f32.max(ui.painter().layout_no_wrap(first_word_line(&c.label), FontId::proportional(11.5), TEXT).size().x + 10.0).min(96.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 72.0), Sense::click());
        let p = ui.painter();
        let inspected = self.inspected.as_deref() == Some(c.id.as_str());
        if toggled {
            p.rect_filled(rect, 4.0, Color32::from_rgb(0xDD, 0xE8, 0xF6));
        }
        if resp.hovered() {
            p.rect_filled(rect, 4.0, Color32::from_gray(228));
        }
        if inspected {
            p.rect_stroke(rect, 4.0, Stroke::new(1.5, engine.color()), StrokeKind::Inside);
        }
        let icon = Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 20.0), Vec2::splat(28.0));
        let col = if enabled { engine.color() } else { Color32::from_gray(190) };
        p.rect_filled(icon, 6.0, col);
        p.text(icon.center(), Align2::CENTER_CENTER, initials(&c.label), FontId::proportional(12.0), Color32::WHITE);
        let label_color = if enabled { TEXT } else { Color32::from_gray(160) };
        let galley = p.layout(c.label.clone(), FontId::proportional(11.5), label_color, rect.width() - 4.0);
        let gpos = Pos2::new(rect.center().x - galley.size().x / 2.0, rect.top() + 38.0);
        p.galley(gpos, galley, label_color);
        if c.is_container() {
            p.text(Pos2::new(rect.right() - 7.0, rect.top() + 8.0), Align2::CENTER_CENTER, "v", FontId::proportional(11.0), MUTED);
        }
        let resp = resp.on_hover_text(format!("{}\n\nMotor: {}", c.tooltip.clone().unwrap_or_else(|| c.label.clone()), engine.name()));
        if resp.clicked() {
            if c.is_container() {
                let same = self.open_menu.as_ref().map(|(id, _)| id == &c.id).unwrap_or(false);
                self.open_menu = if same { None } else { Some((c.id.clone(), rect)) };
            } else {
                self.open_menu = None;
            }
            self.click(c);
        }
    }

    fn toggle_state(&self, id: &str) -> bool {
        match id {
            "showGridlines" => self.sim.gridlines,
            "snapToGrid" => self.sim.snap,
            "lockObjects" => self.sim.lock,
            "phoneLayout" => self.sim.phone_layout,
            "togglePauseQueryVisuals" => self.sim.pause_queries,
            "formatPainter" => self.sim.format_painter,
            "optimizationPresetsPerformance" => self.sim.preset == "Query reduction",
            "optimizationPresetsInteractivity" => self.sim.preset == "Interactivity",
            "optimizationPresetsCustomize" => self.sim.preset == "Customize",
            p => self.sim.pane_visible(p).unwrap_or(false),
        }
    }

    fn menu_popup(&mut self, ctx: &egui::Context) {
        let Some((id, anchor)) = self.open_menu.clone() else { return };
        let Some((_, _, cmd)) = ribbon::find(&self.map, &id) else { return };
        let cmd = cmd.clone();
        let mut clicked: Option<Command> = None;
        let area = egui::Area::new(egui::Id::new("ribbon_menu")).order(egui::Order::Foreground).fixed_pos(anchor.left_bottom() + Vec2::new(0.0, 2.0)).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_min_width(240.0);
                ui.label(egui::RichText::new(&cmd.label).strong());
                ui.separator();
                for item in &cmd.items {
                    let e = Engine::of(&item.engine);
                    let enabled = self.sim.enabled(&item.id);
                    let resp = ui.add_enabled(enabled, egui::Button::new(egui::RichText::new(format!("■  {}", item.label)).color(if enabled { TEXT } else { Color32::from_gray(160) })).frame(false));
                    ui.painter().rect_filled(Rect::from_min_size(resp.rect.left_center() - Vec2::new(0.0, 4.0), Vec2::splat(8.0)), 2.0, e.color());
                    if resp.clicked() {
                        clicked = Some(item.clone());
                    }
                }
            });
        });
        if let Some(item) = clicked {
            self.click(&item);
            self.open_menu = None;
        } else if ctx.input(|i| i.pointer.any_click()) && !area.response.hovered() && !ctx.is_pointer_over_area() {
            self.open_menu = None;
        }
    }

    // ---------------- data pane ----------------
    fn data_pane(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Dados").strong().size(14.0));
        ui.label(egui::RichText::new("Clique numa tabela, coluna ou medida para abrir a aba contextual.").size(11.0).color(MUTED));
        ui.separator();
        egui::ScrollArea::vertical().id_salt("data_scroll").show(ui, |ui| {
            let mut new_sel = None;
            for (ti, t) in self.sim.tables.iter().enumerate() {
                let sel = self.sim.selection == Selection::Table(ti);
                let icon = if t.date_table { "[D]" } else if t.calculated { "ƒ" } else { "[T]" };
                let r = ui.selectable_label(sel, egui::RichText::new(format!("{icon} {}", t.name)).strong());
                if r.clicked() {
                    new_sel = Some(Selection::Table(ti));
                }
                ui.indent(("tbl", ti), |ui| {
                    for (mi, m) in t.measures.iter().enumerate() {
                        let s = self.sim.selection == Selection::Measure(ti, mi);
                        if ui.selectable_label(s, egui::RichText::new(format!("🖩 {}", m.name)).color(Color32::from_rgb(0x2E, 0x7D, 0x4F))).on_hover_text(format!("Medida · formato {}", m.format)).clicked() {
                            new_sel = Some(Selection::Measure(ti, mi));
                        }
                    }
                    for (ci, c) in t.columns.iter().enumerate() {
                        let s = self.sim.selection == Selection::Column(ti, ci);
                        let glyph = if c.data_type.contains("number") { "Σ" } else if c.calculated { "ƒ" } else { "·" };
                        let tip = format!("{} · {} · resumo {} · categoria {}{}", c.data_type, c.format, c.summarize, c.category, c.sort_by.as_ref().map(|s| format!(" · ordenar por {s}")).unwrap_or_default());
                        if ui.selectable_label(s, format!("{glyph} {}", c.name)).on_hover_text(tip).clicked() {
                            new_sel = Some(Selection::Column(ti, ci));
                        }
                    }
                });
            }
            if let Some(s) = new_sel {
                self.sim.selection = s;
            }
            ui.add_space(8.0);
            ui.label(egui::RichText::new(format!("Consultas M: {} · Relações: {} · Funções RLS: {}", self.sim.queries.len(), self.sim.relationships.len(), self.sim.roles.len())).size(11.0).color(MUTED));
            ui.label(egui::RichText::new("Fontes recentes:").size(11.0).color(MUTED));
            for r in self.sim.recent.iter().take(5) {
                ui.label(egui::RichText::new(format!("  • {r}")).size(11.0).color(MUTED));
            }
        });
    }

    // ---------------- inspector ----------------
    fn inspector(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Inspetor do comando").strong().size(14.0));
        ui.separator();
        egui::ScrollArea::vertical().id_salt("insp_scroll").show(ui, |ui| {
            let found = self.inspected.as_ref().and_then(|id| ribbon::find(&self.map, id)).map(|(t, g, c)| (t.clone(), g.clone(), c.clone()));
            if let Some((tab, group, c)) = found {
                let e = Engine::of(&c.engine);
                ui.label(egui::RichText::new(&c.label).size(17.0).strong());
                ui.label(egui::RichText::new(format!("{}  ·  aba {}  ›  grupo {}", c.id, tab.title, group.title)).size(11.5).color(MUTED));
                ui.label(egui::RichText::new(format!("{} · origem {}", c.kind, tab.source)).size(11.0).color(MUTED));
                if let Some(t) = &c.tooltip {
                    ui.label(egui::RichText::new(format!("“{t}”")).italics().size(11.5));
                }
                ui.add_space(6.0);
                let steps: Vec<(&str, String, Color32)> = vec![
                    ("1 · Ribbon (WebView2)", format!("controle {} \"{}\"", c.kind, c.id), Color32::from_gray(120)),
                    ("2 · Handler JS", c.js_handler.clone().or(c.actor.clone()).unwrap_or_else(|| "registerExecutionHandler (ver docs)".into()), ACCENT),
                    ("3 · Ponte", c.bridge.clone().unwrap_or_else(|| "—".into()), Color32::from_rgb(0x55, 0x55, 0xAA)),
                    ("4 · Camada .NET", c.dotnet.clone().unwrap_or_else(|| "—".into()), Color32::from_rgb(0x44, 0x66, 0x88)),
                    ("5 · Motor real", c.engine.clone(), e.color()),
                ];
                for (i, (title, body, color)) in steps.iter().enumerate() {
                    egui::Frame::default().fill(color.gamma_multiply(0.09)).stroke(Stroke::new(1.0, color.gamma_multiply(0.6))).corner_radius(CornerRadius::same(5)).inner_margin(6.0).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new(*title).strong().size(11.5).color(*color));
                        ui.label(egui::RichText::new(body).size(11.5).monospace());
                    });
                    if i + 1 < steps.len() {
                        ui.vertical_centered(|ui| ui.label(egui::RichText::new("v").color(MUTED)));
                    }
                }
                ui.add_space(6.0);
                egui::Grid::new("io").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    for (k, v) in [("Entra", &c.inputs), ("Muda", &c.state_change), ("Sai", &c.outputs)] {
                        ui.label(egui::RichText::new(k).strong());
                        ui.label(egui::RichText::new(v.clone().unwrap_or_default()).size(11.5));
                        ui.end_row();
                    }
                });
                if c.estimated {
                    ui.label(egui::RichText::new("Parte desta linha é estimada (ver MECHANICS.md).").color(Color32::from_rgb(0xB0, 0x6A, 0x00)).size(11.0));
                }
                if c.is_container() {
                    ui.label(egui::RichText::new(format!("Menu com {} itens — abra pela ribbon.", c.items.len())).size(11.0).color(MUTED));
                }
            } else {
                ui.label("Selecione um botão da ribbon.");
            }
            ui.add_space(8.0);
            ui.separator();
            ui.label(egui::RichText::new("Resultado").strong());
            ui.label(egui::RichText::new(&self.last_result).size(12.0));
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Registro de execução").strong());
            for l in self.sim.log.iter().rev().take(14) {
                let e = Engine::of(&l.engine);
                ui.horizontal_wrapped(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(9.0), Sense::hover());
                    ui.painter().rect_filled(r, 2.0, e.color());
                    ui.label(egui::RichText::new(format!("{} -> {}", l.command, l.result)).size(11.0));
                });
            }
        });
    }

    // ---------------- report canvas ----------------
    fn canvas(&mut self, ui: &mut egui::Ui) {
        let full = ui.available_rect_before_wrap();
        ui.painter().rect_filled(full, 0.0, CANVAS_BG);
        let tabs_h = 30.0;
        let area = Rect::from_min_max(full.min + Vec2::new(16.0, 14.0), Pos2::new(full.right() - 16.0, full.bottom() - tabs_h - 10.0));
        let aspect = if self.sim.phone_layout { 9.0 / 16.0 } else { 16.0 / 9.0 };
        let mut w = area.width();
        let mut h = w / aspect;
        if h > area.height() {
            h = area.height();
            w = h * aspect;
        }
        let page = Rect::from_center_size(area.center(), Vec2::new(w.max(10.0), h.max(10.0)));
        let p = ui.painter().clone();
        p.rect_filled(page.translate(Vec2::new(2.0, 3.0)), 2.0, Color32::from_black_alpha(25));
        p.rect_filled(page, 2.0, Color32::WHITE);
        if self.sim.gridlines {
            let step = page.width() / 32.0;
            let mut x = page.left();
            while x < page.right() {
                let mut y = page.top();
                while y < page.bottom() {
                    p.circle_filled(Pos2::new(x, y), 0.8, Color32::from_gray(200));
                    y += step;
                }
                x += step;
            }
        }
        let theme = THEMES[self.sim.report.theme].1;
        let accent = Color32::from_rgb(theme[0], theme[1], theme[2]);
        // The page's visuals are the same ones the Visuals view edits: same fields, format, place and size.
        self.lab.sync_in(&self.sim);
        self.lab.page_area(ui, page, true);
        self.lab.sync_out(&mut self.sim);
        for v in &self.sim.page().visuals {
            if let Some(g) = v.group {
                let r = Rect::from_min_size(Pos2::new(page.left() + v.x * page.width(), page.top() + v.y * page.height()), Vec2::new(v.w * page.width(), v.h * page.height()));
                p.text(r.right_top() + Vec2::new(-6.0, 5.0), Align2::RIGHT_TOP, format!("grupo {g}"), FontId::proportional(10.0), MUTED);
            }
        }
        // page tabs
        let tabs_rect = Rect::from_min_max(Pos2::new(full.left(), full.bottom() - tabs_h), full.max);
        p.rect_filled(tabs_rect, 0.0, Color32::from_gray(245));
        let mut x = tabs_rect.left() + 10.0;
        let names: Vec<String> = self.sim.report.pages.iter().map(|pg| pg.name.clone()).collect();
        for (i, n) in names.iter().enumerate() {
            let gal = p.layout_no_wrap(n.clone(), FontId::proportional(12.0), TEXT);
            let r = Rect::from_min_size(Pos2::new(x, tabs_rect.top() + 3.0), Vec2::new(gal.size().x + 20.0, tabs_h - 6.0));
            let resp = ui.interact(r, ui.id().with(("pagetab", i)), Sense::click());
            let active = i == self.sim.report.current;
            p.rect_filled(r, 3.0, if active { Color32::WHITE } else if resp.hovered() { Color32::from_gray(232) } else { Color32::from_gray(245) });
            if active {
                p.rect_filled(Rect::from_min_size(r.left_bottom() - Vec2::new(0.0, 2.0), Vec2::new(r.width(), 2.0)), 0.0, accent);
            }
            p.text(r.center(), Align2::CENTER_CENTER, n, FontId::proportional(12.0), TEXT);
            if resp.clicked() {
                self.sim.report.current = i;
                self.sim.selection = Selection::None;
            }
            x = r.right() + 4.0;
        }
        let plus = Rect::from_min_size(Pos2::new(x + 2.0, tabs_rect.top() + 4.0), Vec2::new(24.0, tabs_h - 8.0));
        let pr = ui.interact(plus, ui.id().with("addpage"), Sense::click()).on_hover_text("Nova página (insertBlankPage)");
        p.text(plus.center(), Align2::CENTER_CENTER, "+", FontId::proportional(16.0), if pr.hovered() { ACCENT } else { MUTED });
        if pr.clicked() {
            if let Some((_, _, c)) = ribbon::find(&self.map, "insertBlankPage") {
                let c = c.clone();
                self.click(&c);
            }
        }
        p.text(tabs_rect.right_center() - Vec2::new(12.0, 0.0), Align2::RIGHT_CENTER, format!("Página {} de {} · tema {} · {}", self.sim.report.current + 1, names.len(), THEMES[self.sim.report.theme].0, if self.sim.pause_queries { "consultas pausadas" } else { "consultas ativas" }), FontId::proportional(11.0), MUTED);
        ui.allocate_rect(full, Sense::hover());
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.add_space(6.0);
            for e in Engine::ALL {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                ui.painter().rect_filled(r, 2.0, e.color());
                ui.label(egui::RichText::new(e.name()).size(11.0).color(MUTED));
                ui.add_space(6.0);
            }
            let _ = self.engine_of("newMeasure");
        });
    }
}

fn count(cs: &[Command]) -> usize {
    cs.iter().map(|c| 1 + count(&c.items)).sum()
}

fn initials(label: &str) -> String {
    let words: Vec<&str> = label.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    match words.len() {
        0 => "·".into(),
        1 => words[0].chars().take(2).collect(),
        _ => words.iter().take(2).filter_map(|w| w.chars().next()).collect::<String>().to_uppercase(),
    }
}

fn first_word_line(label: &str) -> String {
    label.split_whitespace().max_by_key(|w| w.len()).unwrap_or("").to_string()
}

fn draw_visual_body(p: &egui::Painter, r: Rect, kind: &str, accent: Color32, seed: usize) {
    if r.height() < 8.0 || r.width() < 8.0 {
        return;
    }
    let k = kind.to_ascii_lowercase();
    if k.contains("chart") {
        let n = 7;
        let bw = r.width() / (n as f32 * 1.6);
        for i in 0..n {
            let hgt = 0.25 + 0.7 * (((i * 37 + seed * 13) % 10) as f32 / 10.0);
            let x = r.left() + i as f32 * bw * 1.6 + bw * 0.3;
            p.rect_filled(Rect::from_min_max(Pos2::new(x, r.bottom() - r.height() * hgt), Pos2::new(x + bw, r.bottom())), 1.0, accent);
        }
        p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, Color32::from_gray(200)));
    } else if k == "card" {
        p.text(r.center(), Align2::CENTER_CENTER, "1,24 mi", FontId::proportional((r.height() * 0.35).clamp(10.0, 30.0)), TEXT);
    } else if k == "table" {
        let rows = ((r.height() / 16.0) as usize).min(12);
        for i in 0..rows {
            let y = r.top() + i as f32 * 16.0;
            if i == 0 {
                p.rect_filled(Rect::from_min_size(Pos2::new(r.left(), y), Vec2::new(r.width(), 14.0)), 0.0, accent.gamma_multiply(0.18));
            }
            p.line_segment([Pos2::new(r.left(), y + 15.0), Pos2::new(r.right(), y + 15.0)], Stroke::new(0.5, Color32::from_gray(225)));
        }
    } else if k.starts_with("shape") {
        p.rect_stroke(r.shrink(4.0), 6.0, Stroke::new(2.0, accent), StrokeKind::Inside);
    } else if k.starts_with("button") {
        p.rect_filled(Rect::from_center_size(r.center(), Vec2::new(r.width() * 0.7, 22.0f32.min(r.height()))), 4.0, accent);
    } else {
        p.rect_filled(r.shrink(6.0), 3.0, accent.gamma_multiply(0.12));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frames += 1;
        self.auto_select_context_tab();
        // 300 ms model-change debounce (applyModelChanges): flush when the timer runs out.
        let now_ms = ctx.input(|i| i.time) * 1000.0;
        if self.sim.change_deadline_ms.is_some() {
            if let Some(batch) = self.sim.tick(now_ms) {
                self.last_result = format!("{}\nLote enviado após 300 ms sem mudanças: {}", self.last_result, batch.join(" | "));
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
        } else {
            self.sim.now_ms = now_ms;
        }

        egui::TopBottomPanel::top("title").exact_height(34.0).frame(egui::Frame::default().fill(TITLE_BG)).show(ctx, |ui| self.title_bar(ui));
        // a Power BI file dropped on the window opens like File > Open
        let dropped: Option<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()));
        if let Some(p) = dropped {
            self.files.open(&p.display().to_string(), &mut self.sim, &mut self.lab);
            self.view = View::Files;
        }
        if self.view == View::Files {
            let (sim, lab, fl) = (&mut self.sim, &mut self.lab, &mut self.files);
            egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::WHITE).inner_margin(10.0)).show(ctx, |ui| fl.ui(ui, sim, lab));
        } else if self.view == View::Visuals {
            egui::TopBottomPanel::bottom("status").exact_height(24.0).frame(egui::Frame::default().fill(Color32::from_gray(243))).show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Lote 1 · capabilities de desktop.min.js (dataRoles, conditions, objects) · temas de sharedresources · docs/lote1").size(11.0).color(MUTED));
                });
            });
            self.lab.sync_in(&self.sim);
            egui::SidePanel::left("vis_catalog").default_width(200.0).min_width(160.0).frame(egui::Frame::default().fill(Color32::from_rgb(0xFA, 0xFA, 0xFB)).inner_margin(8.0)).show(ctx, |ui| self.lab.catalog_panel(ui));
            egui::SidePanel::right("vis_format").default_width(330.0).min_width(260.0).max_width(460.0).frame(egui::Frame::default().fill(Color32::WHITE).inner_margin(10.0)).show(ctx, |ui| self.lab.format_panel(ui));
            let sim = &self.sim;
            let lab = &mut self.lab;
            egui::SidePanel::right("vis_fields").default_width(270.0).min_width(220.0).frame(egui::Frame::default().fill(Color32::from_rgb(0xFA, 0xFA, 0xFB)).inner_margin(8.0)).show(ctx, |ui| lab.fields_panel(ui, sim));
            let sim = &self.sim;
            let lab = &mut self.lab;
            egui::CentralPanel::default().frame(egui::Frame::default().fill(CANVAS_BG)).show(ctx, |ui| lab.canvas(ui, sim));
            // every edit (fields, format, type, place, size, inserts) goes to the report page
            self.lab.sync_out(&mut self.sim);
        } else {
        egui::TopBottomPanel::top("tabs").exact_height(32.0).frame(egui::Frame::default().fill(Color32::WHITE)).show(ctx, |ui| self.tab_strip(ui));
        egui::TopBottomPanel::top("ribbon").exact_height(106.0).frame(egui::Frame::default().fill(RIBBON_BG).inner_margin(egui::Margin { left: 4, right: 4, top: 6, bottom: 2 }).stroke(Stroke::new(1.0, Color32::from_gray(222)))).show(ctx, |ui| self.ribbon_body(ui));
        egui::TopBottomPanel::bottom("status").exact_height(24.0).frame(egui::Frame::default().fill(Color32::from_gray(243))).show(ctx, |ui| self.status_bar(ui));
        egui::SidePanel::right("inspector").default_width(340.0).max_width(420.0).min_width(280.0).frame(egui::Frame::default().fill(Color32::WHITE).inner_margin(10.0)).show(ctx, |ui| self.inspector(ui));
        egui::SidePanel::right("data").default_width(200.0).max_width(260.0).min_width(170.0).frame(egui::Frame::default().fill(Color32::from_rgb(0xFA, 0xFA, 0xFB)).inner_margin(8.0)).show(ctx, |ui| self.data_pane(ui));
        egui::CentralPanel::default().frame(egui::Frame::default().fill(CANVAS_BG)).show(ctx, |ui| self.canvas(ui));
        self.menu_popup(ctx);
        }

        if let Some(path) = self.screenshot.clone() {
            ctx.request_repaint();
            if self.frames >= 120 && !self.screenshot_requested {
                self.screenshot_requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            let shot = ctx.input(|i| {
                i.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None })
            });
            if let Some(img) = shot {
                let [w, h] = img.size;
                let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
                if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                    if let Some(parent) = std::path::Path::new(&path).parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if let Err(e) = buf.save(&path) {
                        eprintln!("could not save screenshot: {e}");
                    }
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else if self.screenshot_requested && self.frames > 600 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1)).cloned();
    let view = args.iter().position(|a| a == "--view").and_then(|i| args.get(i + 1)).cloned();
    if let Some(i) = args.iter().position(|a| a == "--inspect") {
        // no window: read a Power BI file and write what was found as JSON
        let input = args.get(i + 1).cloned().unwrap_or_default();
        let out = args.get(i + 2).cloned().unwrap_or_else(|| "inspect.json".into());
        let v = files::inspect_to_json(std::path::Path::new(&input));
        let _ = std::fs::write(&out, serde_json::to_string_pretty(&v).unwrap_or_default());
        return Ok(());
    }
    if let Some(i) = args.iter().position(|a| a == "--resave") {
        // no window: open a file into the report and save it again (.pbix or .pbit by extension)
        let (input, out) = (args.get(i + 1).cloned().unwrap_or_default(), args.get(i + 2).cloned().unwrap_or_default());
        let (mut sim, mut lab, mut fl) = (Sim::new(), visuals::VisualLab::new(), files::FileLab::new());
        fl.open(&input, &mut sim, &mut lab);
        fl.save_path = out.clone();
        fl.save(&sim, &lab, out.to_lowercase().ends_with(".pbit"));
        let _ = std::fs::write(format!("{out}.log.txt"), &fl.message);
        return Ok(());
    }
    let open = args.iter().position(|a| a == "--open").and_then(|i| args.get(i + 1)).cloned().or_else(|| {
        // like PBIDesktop.exe <file>: a bare path argument opens it
        args.iter().skip(1).find(|a| !a.starts_with("--") && pbix::OPEN_EXTENSIONS.iter().any(|e| a.to_lowercase().ends_with(&format!(".{e}")))).cloned()
    });
    let mut viewport = egui::ViewportBuilder::default().with_title("Open BI · Ribbon Explorer").with_inner_size([1440.0, 860.0]).with_min_inner_size([900.0, 560.0]);
    if screenshot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };
    #[cfg(target_os = "macos")]
    if screenshot.is_some() {
        use winit::platform::macos::EventLoopBuilderExtMacOS;
        options.event_loop_builder = Some(Box::new(|b| {
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    options.run_and_return = true;
    eframe::run_native("Open BI Ribbon Explorer", options, Box::new(move |cc| Ok(Box::new(App::new(cc, screenshot, view, open)))))
}
