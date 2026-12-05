//! The "Arquivos" view: open what Power BI opens, show every part, load it into the report and
//! save it back as .pbix or .pbit. File rules live in pbix.rs.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use egui::{Color32, RichText};
use serde_json::{json, Value};

use crate::pbix::{self, Doc, FileKind, ModelTable};
use crate::sim::{self, Page, Selection, Sim, Table, Visual};
use crate::visuals::{self, Container, Rc, VisualLab};

pub struct FileLab {
    pub path: String,
    pub doc: Option<Doc>,
    pub sel_part: Option<usize>,
    pub message: String,
    pub description: String,
    pub save_path: String,
    /// section names of the loaded report, by sim page index, to write the same sections back
    pub section_names: Vec<String>,
    pub page_sizes: Vec<(f32, f32)>,
    filter: String,
    show_m: bool,
}

impl FileLab {
    pub fn new() -> Self {
        FileLab { path: String::new(), doc: None, sel_part: None, message: "Digite o caminho de um arquivo do Power BI (.pbix, .pbit, .pbip, .pbir, .pbids, .xlsx) ou arraste o arquivo para a janela.".into(), description: String::new(), save_path: String::new(), section_names: vec![], page_sizes: vec![], filter: String::new(), show_m: false }
    }

    pub fn open(&mut self, path: &str, sim: &mut Sim, lab: &mut VisualLab) {
        let p = PathBuf::from(path.trim().trim_matches('"'));
        self.path = p.display().to_string();
        match pbix::open(&p) {
            Ok(doc) => {
                self.sel_part = doc.parts.iter().position(|x| x.name.eq_ignore_ascii_case("/Report/Layout")).or(Some(0));
                self.description = doc.text("/Metadata").and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok()).and_then(|v| v.get("FileDescription").and_then(|s| s.as_str()).map(String::from)).unwrap_or_default();
                let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "relatorio".into());
                self.save_path = p.with_file_name(format!("{stem} (Open BI).pbix")).display().to_string();
                let loaded = matches!(doc.kind, FileKind::Pbix | FileKind::Pbit | FileKind::AutoRecover | FileKind::Pbip | FileKind::Pbir) && (!doc.pages.is_empty() || !doc.tables.is_empty());
                self.message = format!("{} aberto: {} partes, {} página(s), {} tabela(s).", doc.kind.label(), doc.parts.len(), doc.pages.len(), doc.tables.len());
                self.doc = Some(doc);
                if loaded {
                    let n = self.load_into(sim, lab);
                    self.message.push_str(&format!(" {n} visual(is) carregado(s) no relatório."));
                }
            }
            Err(e) => {
                self.doc = None;
                self.message = format!("Não foi possível abrir: {e}");
            }
        }
    }

    /// Puts the opened report and model into the simulated Power BI: tables, relationships,
    /// queries and every page with its visuals (each keeps its own definition).
    pub fn load_into(&mut self, sim: &mut Sim, lab: &mut VisualLab) -> usize {
        let Some(doc) = &self.doc else { return 0 };
        let tables: Vec<&ModelTable> = doc.tables.iter().filter(|t| !(t.hidden && (t.name.starts_with("LocalDateTable_") || t.name.starts_with("DateTableTemplate_")))).collect();
        if !tables.is_empty() {
            sim.tables = tables
                .iter()
                .map(|t| Table {
                    name: t.name.clone(),
                    columns: t.columns.iter().map(|c| {
                        let mut col = sim::col(&c.0, tom_to_sim_type(&c.1));
                        col.calculated = c.2;
                        col
                    }).collect(),
                    measures: t.measures.iter().map(|m| sim::Measure { name: m.0.clone(), data_type: "Decimal number".into(), format: "General".into() }).collect(),
                    calculated: false,
                    date_table: false,
                    from_query: true,
                })
                .collect();
            sim.relationships = doc.relationships.clone();
        }
        if !doc.queries.is_empty() {
            sim.queries = doc.queries.clone();
        } else if !tables.is_empty() {
            sim.queries = tables.iter().map(|t| t.name.clone()).collect();
        }
        let fields = VisualLab::fields(sim);
        let mut count = 0;
        if !doc.pages.is_empty() {
            self.section_names.clear();
            self.page_sizes.clear();
            let mut pages = vec![];
            for (pi, pd) in doc.pages.iter().enumerate() {
                let (w, h) = (pd.width.max(1.0), pd.height.max(1.0));
                let mut vs = vec![];
                for (i, vc) in pd.visuals.iter().enumerate() {
                    let Some(c) = container_of(vc, lab, &fields, i, pi) else { continue };
                    let n = |k: &str, d: f32| vc.get(k).and_then(|x| x.as_f64()).map(|x| x as f32).unwrap_or(d);
                    let (x, y, vw, vh) = (n("x", c.pos.x), n("y", c.pos.y), n("width", c.pos.w), n("height", c.pos.h));
                    vs.push(Visual {
                        kind: lab.def(&c.visual_type).map(|d| d.title.clone()).unwrap_or_else(|| c.visual_type.clone()),
                        x: x / w,
                        y: y / h,
                        w: vw / w,
                        h: vh / h,
                        group: None,
                        def: Some(c),
                        placed: true,
                    });
                }
                count += vs.len();
                self.section_names.push(pd.name.clone());
                self.page_sizes.push((w, h));
                pages.push(Page { name: pd.display_name.clone(), visuals: vs });
            }
            sim.report.pages = pages;
            sim.report.current = 0;
        }
        sim.selection = Selection::None;
        sim.undo.clear();
        sim.redo.clear();
        lab.sync_in(sim);
        count
    }

    /// Report/Layout for the current pages: each section and visual container the file already
    /// had keeps everything Open BI doesn't edit (filters, vcObjects, query, other layouts); position,
    /// type, fields and edited format properties are written over it.
    pub fn layout_json(&self, sim: &Sim, lab: &VisualLab) -> Value {
        let orig = self.doc.as_ref().and_then(|d| d.layout.clone());
        let orig_sections: Vec<Value> = orig.as_ref().and_then(|l| l.get("sections")).and_then(|s| s.as_array()).cloned().unwrap_or_default();
        let fields = VisualLab::fields(sim);
        let mut sections = vec![];
        for (pi, page) in sim.report.pages.iter().enumerate() {
            let name = self.section_names.get(pi).cloned().unwrap_or_else(|| format!("ReportSection{:08x}", 0x5EC7_0000u32 + pi as u32));
            let (w, h) = self.page_sizes.get(pi).copied().unwrap_or((visuals::PAGE_W, visuals::PAGE_H));
            let mut sec = orig_sections.iter().find(|s| s.get("name").and_then(|n| n.as_str()) == Some(&name)).cloned().unwrap_or_else(|| json!({ "name": name, "width": w, "height": h, "displayOption": 1, "config": "{}", "filters": "[]" }));
            sec["displayName"] = json!(page.name);
            sec["ordinal"] = json!(pi);
            let orig_vcs: Vec<Value> = sec.get("visualContainers").and_then(|v| v.as_array()).cloned().unwrap_or_default();
            let mut vcs = vec![];
            for (i, v) in page.visuals.iter().enumerate() {
                let mut c = v.def.clone().unwrap_or_else(|| Container {
                    name: format!("v{pi}x{i}"),
                    visual_type: VisualLab::type_for_kind(&v.kind).to_string(),
                    pos: visuals::DEFAULT_VISUAL_POSITION,
                    z: i as i32,
                    tab_order: i as i32,
                    wells: Default::default(),
                    objects: Default::default(),
                    conversion_source: None,
                    auto_select: false,
                });
                c.pos = Rc { x: (v.x * w).round(), y: (v.y * h).round(), w: (v.w * w).round(), h: (v.h * h).round() };
                let orig_vc = orig_vcs.iter().find(|o| config_of(o).and_then(|cfg| cfg.get("name").and_then(|n| n.as_str()).map(String::from)).as_deref() == Some(&c.name));
                vcs.push(write_container(&c, orig_vc, lab, &fields));
            }
            sec["visualContainers"] = Value::Array(vcs);
            sections.push(sec);
        }
        let mut out = orig.unwrap_or_else(|| json!({ "id": 0, "resourcePackages": [], "config": "{\"version\":\"5.59\"}", "layoutOptimization": 0 }));
        out["sections"] = Value::Array(sections);
        out
    }

    /// Writes .pbix or .pbit from the opened file (every part it had) with the edited report.
    pub fn save(&mut self, sim: &Sim, lab: &VisualLab, template: bool) {
        let mut target = PathBuf::from(self.save_path.trim().trim_matches('"'));
        target.set_extension(if template { "pbit" } else { "pbix" });
        if self.doc.as_ref().map(|d| d.path == target).unwrap_or(false) {
            self.message = "Escolha outro nome: o Open BI não grava por cima do arquivo aberto.".into();
            return;
        }
        match self.package_bytes(sim, lab, template).and_then(|b| std::fs::write(&target, &b).map(|_| b.len()).map_err(|e| e.to_string())) {
            Ok(n) => {
                self.save_path = target.display().to_string();
                self.message = format!("Salvo {} ({} KB): {}", if template { "como modelo .pbit" } else { "como .pbix" }, n / 1024, target.display());
            }
            Err(e) => self.message = format!("Não foi possível salvar: {e}"),
        }
    }

    pub fn package_bytes(&self, sim: &Sim, lab: &VisualLab, template: bool) -> Result<Vec<u8>, String> {
        let mut parts: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        let mut ct = None;
        if let Some(d) = &self.doc {
            if matches!(d.kind, FileKind::Pbix | FileKind::Pbit | FileKind::AutoRecover) {
                for p in &d.parts {
                    parts.insert(p.name.clone(), p.data.clone());
                }
                ct = d.content_types.clone();
            }
        }
        // the report always goes back as Report/Layout (Validate forbids Layout + Report/definition)
        parts.retain(|k, _| !k.to_lowercase().starts_with("/report/definition/"));
        parts.insert("/Report/Layout".into(), pbix::encode_utf16(&self.layout_json(sim, lab).to_string()));
        let has_schema = parts.keys().any(|k| k.eq_ignore_ascii_case("/DataModelSchema"));
        let has_model = parts.keys().any(|k| k.eq_ignore_ascii_case("/DataModel"));
        if !has_schema && (template || !has_model) {
            let doc_model = self.doc.as_ref().and_then(|d| d.model.clone());
            let schema = doc_model.unwrap_or_else(|| pbix::schema_from_tables(&model_tables(sim), &sim.relationships));
            parts.insert("/DataModelSchema".into(), pbix::encode_utf16(&schema.to_string()));
            if !template {
                parts.retain(|k, _| !k.eq_ignore_ascii_case("/DataModel"));
            }
        }
        if template {
            // TemplateManager.PromptForTemplateDescription → Metadata.FileDescription
            let mut meta = parts.get("/Metadata").map(|b| pbix::decode_text(b, pbix::Enc::Utf16)).and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok()).unwrap_or_else(|| json!({ "Version": 5, "AutoCreatedRelationships": [], "CreatedFromRelease": "Unknown" }));
            if meta.is_object() {
                meta["FileDescription"] = json!(self.description);
                parts.insert("/Metadata".into(), pbix::encode_utf16(&meta.to_string()));
            }
        }
        pbix::write_package(&parts, ct.as_deref(), template)
    }

    // ---------------------------------------------------------------- view

    pub fn ui(&mut self, ui: &mut egui::Ui, sim: &mut Sim, lab: &mut VisualLab) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Arquivo").strong());
            let r = ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(ui.available_width() - 260.0).hint_text("C:\\pasta\\relatório.pbix"));
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button("Abrir").clicked() || enter {
                let p = self.path.clone();
                self.open(&p, sim, lab);
            }
            if ui.add_enabled(self.doc.is_some(), egui::Button::new("Recarregar no relatório")).on_hover_text("Põe de novo as páginas, visuais e o modelo do arquivo no relatório").clicked() {
                let n = self.load_into(sim, lab);
                self.message = format!("{n} visual(is) carregado(s) no relatório.");
            }
        });
        ui.label(RichText::new(format!("Abre: {} (Files.AllPowerBIFilesFilter + linha de comando)", pbix::OPEN_EXTENSIONS.iter().map(|e| format!(".{e}")).collect::<Vec<_>>().join(" "))).size(10.5).color(Color32::from_gray(120)));
        ui.label(RichText::new(&self.message).size(12.0));
        ui.separator();
        let Some(doc) = self.doc.clone() else {
            ui.add_space(20.0);
            ui.label(RichText::new("Nenhum arquivo aberto.").color(Color32::from_gray(130)));
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(doc.kind.label()).strong());
            if let Some(v) = &doc.version {
                ui.label(format!("· formato {v}"));
            }
            ui.label(format!("· {} partes · {} páginas · {} visuais · {} tabelas · {} medidas · {} consultas M · {} relações", doc.parts.len(), doc.pages.len(), doc.pages.iter().map(|p| p.visuals.len()).sum::<usize>(), doc.tables.len(), doc.tables.iter().map(|t| t.measures.len()).sum::<usize>(), doc.queries.len(), doc.relationships.len()));
        });
        for p in &doc.problems {
            ui.label(RichText::new(format!("Erro: {p}")).color(Color32::from_rgb(0xC0, 0x30, 0x30)));
        }
        for n in &doc.notes {
            ui.label(RichText::new(n).size(11.5).color(Color32::from_rgb(0x55, 0x5B, 0x66)));
        }
        let can_save = matches!(doc.kind, FileKind::Pbix | FileKind::Pbit | FileKind::AutoRecover | FileKind::Pbip | FileKind::Pbir);
        if can_save {
            ui.horizontal(|ui| {
                ui.label("Salvar como");
                ui.add(egui::TextEdit::singleline(&mut self.save_path).desired_width(ui.available_width() - 360.0));
                if ui.button("Salvar .pbix").on_hover_text("PowerBIPackager.Save(includeData: true): todas as partes do arquivo, com o relatório editado").clicked() {
                    self.save(sim, lab, false);
                }
                if ui.button("Salvar modelo .pbit").on_hover_text("Exportar > Modelo: Save(includeData: false) tira o DataModel e leva o DataModelSchema e a descrição").clicked() {
                    self.save(sim, lab, true);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Descrição do modelo (.pbit)");
                ui.add(egui::TextEdit::singleline(&mut self.description).desired_width(ui.available_width() - 10.0));
            });
        }
        ui.separator();
        let avail = ui.available_height();
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            ui.horizontal(|ui| {
                ui.label(RichText::new("Partes do pacote").strong());
                ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("filtrar").desired_width(140.0));
                if doc.m_code.is_some() && ui.selectable_label(self.show_m, "Consultas M").clicked() {
                    self.show_m = !self.show_m;
                }
            });
            egui::ScrollArea::vertical().id_salt("parts").max_height(avail - 30.0).show(ui, |ui| {
                for (i, p) in doc.parts.iter().enumerate() {
                    if !self.filter.is_empty() && !p.name.to_lowercase().contains(&self.filter.to_lowercase()) {
                        continue;
                    }
                    let on = self.sel_part == Some(i);
                    let size = if p.data.len() >= 1024 { format!("{} KB", p.data.len() / 1024) } else { format!("{} B", p.data.len()) };
                    let zip = if p.compressed_size > 0 { if p.deflated { format!(" · ZIP {} KB", p.compressed_size / 1024) } else { " · sem compressão".to_string() } } else { String::new() };
                    let r = ui.selectable_label(on, RichText::new(format!("{}  ({size}{zip})", p.name)).monospace().size(11.5));
                    if r.clicked() {
                        self.sel_part = Some(i);
                        self.show_m = false;
                    }
                    ui.label(RichText::new(doc.describe(p)).size(10.5).color(Color32::from_gray(115)));
                }
            });
            let ui = &mut cols[1];
            if self.show_m {
                ui.label(RichText::new(format!("Consultas M ({})", doc.queries.len())).strong());
                let text = doc.m_code.clone().unwrap_or_default();
                egui::ScrollArea::both().id_salt("mcode").max_height(avail - 30.0).show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(text).monospace().size(11.0)).wrap_mode(egui::TextWrapMode::Extend));
                });
            } else if let Some(p) = self.sel_part.and_then(|i| doc.parts.get(i)) {
                ui.label(RichText::new(&p.name).strong().monospace());
                let mut text = doc.preview(p);
                const MAX: usize = 400_000;
                if text.len() > MAX {
                    let cut = (0..=MAX).rev().find(|&i| text.is_char_boundary(i)).unwrap_or(0);
                    text.truncate(cut);
                    text.push_str("\n… (cortado para exibir)");
                }
                egui::ScrollArea::both().id_salt("preview").max_height(avail - 30.0).show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(text).monospace().size(11.0)).wrap_mode(egui::TextWrapMode::Extend));
                });
            }
        });
    }
}

fn config_of(vc: &Value) -> Option<Value> {
    match vc.get("config") {
        Some(Value::String(s)) => serde_json::from_str(s).ok(),
        Some(v @ Value::Object(_)) => Some(v.clone()),
        _ => None,
    }
}

/// A visual container from the file → Open BI's container; containers without a singleVisual
/// (visual groups) still keep their name and place so they go back to the file.
fn container_of(vc: &Value, lab: &VisualLab, fields: &[visuals::Field], i: usize, page: usize) -> Option<Container> {
    if let Some(c) = visuals::deserialize_container(vc, &lab.cat, fields) {
        return Some(c);
    }
    let cfg = vc.get("config")?;
    let n = |k: &str| vc.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32;
    Some(Container {
        name: cfg.get("name").and_then(|s| s.as_str()).map(String::from).unwrap_or_else(|| format!("p{page}v{i}")),
        visual_type: if cfg.get("singleVisualGroup").is_some() { "group".into() } else { "unknown".into() },
        pos: Rc { x: n("x"), y: n("y"), w: n("width"), h: n("height") },
        z: n("z") as i32,
        tab_order: i as i32,
        wells: Default::default(),
        objects: Default::default(),
        conversion_source: None,
        auto_select: false,
    })
}

fn write_container(c: &Container, orig: Option<&Value>, lab: &VisualLab, fields: &[visuals::Field]) -> Value {
    let fresh = visuals::serialize_container(c, lab.def(&c.visual_type));
    let Some(orig) = orig else {
        let mut v = fresh;
        if let Some(cfg) = v.get("config").cloned() {
            v["config"] = json!(cfg.to_string());
        }
        v["filters"] = json!("[]");
        return v;
    };
    let mut out = orig.clone();
    let mut cfg = config_of(orig).unwrap_or_else(|| json!({}));
    for (k, val) in [("x", c.pos.x), ("y", c.pos.y), ("width", c.pos.w), ("height", c.pos.h)] {
        out[k] = json!(val);
    }
    out["z"] = json!(c.z);
    if let Some(pos) = cfg.pointer_mut("/layouts/0/position") {
        for (k, val) in [("x", c.pos.x), ("y", c.pos.y), ("width", c.pos.w), ("height", c.pos.h)] {
            pos[k] = json!(val);
        }
        pos["z"] = json!(c.z);
    }
    let before = {
        let mut probe = orig.clone();
        probe["config"] = cfg.clone();
        visuals::deserialize_container(&probe, &lab.cat, fields)
    };
    if cfg.get("singleVisual").is_some() {
        let changed_type = before.as_ref().map(|b| b.visual_type != c.visual_type).unwrap_or(true);
        let changed_fields = before.as_ref().map(|b| b.wells != c.wells).unwrap_or(true);
        if changed_type {
            cfg["singleVisual"]["visualType"] = json!(c.visual_type);
        }
        if changed_type || changed_fields {
            if let Some(sv) = fresh.pointer("/config/singleVisual") {
                cfg["singleVisual"]["projections"] = sv["projections"].clone();
                cfg["singleVisual"]["prototypeQuery"] = sv["prototypeQuery"].clone();
            }
            // the stored query and data transforms describe the old fields: Power BI rebuilds them
            if let Some(o) = out.as_object_mut() {
                o.remove("query");
                o.remove("dataTransforms");
            }
        }
        if before.as_ref().map(|b| b.objects != c.objects).unwrap_or(false) {
            if let Some(fo) = fresh.pointer("/config/singleVisual/objects").and_then(|o| o.as_object()) {
                if !cfg["singleVisual"]["objects"].is_object() {
                    cfg["singleVisual"]["objects"] = json!({});
                }
                for (card, inst) in fo {
                    let props = inst.pointer("/0/properties").cloned().unwrap_or(json!({}));
                    let slot = &mut cfg["singleVisual"]["objects"][card];
                    if !slot.is_array() || slot.as_array().map(|a| a.is_empty()).unwrap_or(true) {
                        *slot = json!([{ "properties": {} }]);
                    }
                    if let Some(target) = slot.pointer_mut("/0/properties").and_then(|p| p.as_object_mut()) {
                        for (k, v) in props.as_object().into_iter().flatten() {
                            target.insert(k.clone(), v.clone());
                        }
                    }
                }
            }
        }
    }
    out["config"] = json!(cfg.to_string());
    out
}

fn tom_to_sim_type(t: &str) -> &'static str {
    match t.to_lowercase().as_str() {
        "int64" => "Whole number",
        "double" => "Decimal number",
        "decimal" => "Fixed decimal number",
        "datetime" => "Date/time",
        "boolean" => "True/false",
        "binary" => "Binary",
        _ => "Text",
    }
}

fn sim_to_tom_type(t: &str) -> &'static str {
    let l = t.to_lowercase();
    match () {
        _ if l.contains("whole") => "int64",
        _ if l.contains("fixed") => "decimal",
        _ if l.contains("decimal") || l.contains("number") => "double",
        _ if l.contains("date") => "dateTime",
        _ if l.contains("true") => "boolean",
        _ => "string",
    }
}

fn model_tables(sim: &Sim) -> Vec<ModelTable> {
    sim.tables
        .iter()
        .map(|t| ModelTable {
            name: t.name.clone(),
            hidden: false,
            columns: t.columns.iter().map(|c| (c.name.clone(), sim_to_tom_type(&c.data_type).to_string(), c.calculated)).collect(),
            measures: t.measures.iter().map(|m| (m.name.clone(), String::new())).collect(),
        })
        .collect()
}

/// `--inspect <file> <out.json>`: open a file without a window and write what was read.
pub fn inspect_to_json(path: &Path) -> Value {
    match pbix::open(path) {
        Err(e) => json!({ "error": e }),
        Ok(d) => json!({
            "kind": d.kind.label(),
            "version": d.version,
            "problems": d.problems,
            "notes": d.notes,
            "parts": d.parts.iter().map(|p| json!({ "name": p.name, "bytes": p.data.len(), "deflated": p.deflated, "role": d.describe(p) })).collect::<Vec<_>>(),
            "pages": d.pages.iter().map(|p| json!({ "name": p.name, "displayName": p.display_name, "size": [p.width, p.height],
                "visuals": p.visuals.iter().map(|v| json!({ "name": v.pointer("/config/name"), "type": v.pointer("/config/singleVisual/visualType").or(v.pointer("/config/singleVisualGroup/displayName")), "x": v.get("x"), "y": v.get("y"), "w": v.get("width"), "h": v.get("height"),
                    "projections": v.pointer("/config/singleVisual/projections") })).collect::<Vec<_>>() })).collect::<Vec<_>>(),
            "tables": d.tables.iter().map(|t| json!({ "name": t.name, "hidden": t.hidden, "columns": t.columns.len(), "measures": t.measures.iter().map(|m| &m.0).collect::<Vec<_>>() })).collect::<Vec<_>>(),
            "relationships": d.relationships,
            "queries": d.queries,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_load_edit_and_save_keeps_the_rest_of_the_file() {
        let layout = json!({ "id": 0, "config": "{\"version\":\"5.59\"}", "sections": [{
            "name": "ReportSectionA", "displayName": "Vendas", "width": 1280, "height": 720, "filters": "[{\"x\":1}]",
            "visualContainers": [{ "x": 10, "y": 20, "z": 0, "width": 400, "height": 300, "filters": "[{\"keep\":true}]", "query": "{}",
                "config": json!({ "name": "abc", "layouts": [{ "id": 0, "position": { "x": 10, "y": 20, "z": 0, "width": 400, "height": 300, "tabOrder": 5 } }],
                    "singleVisual": { "visualType": "card", "projections": { "Values": [{ "queryRef": "Sales.Total" }] }, "vcObjects": { "title": [] } } }).to_string() }]
        }]});
        let schema = json!({ "model": { "tables": [{ "name": "Sales", "columns": [{ "name": "Amount", "dataType": "double" }], "measures": [{ "name": "Total", "expression": "1" }] }] } });
        let mut parts = BTreeMap::new();
        parts.insert("/Version".to_string(), pbix::encode_utf16("1.28"));
        parts.insert("/Report/Layout".to_string(), pbix::encode_utf16(&layout.to_string()));
        parts.insert("/DataModelSchema".to_string(), pbix::encode_utf16(&schema.to_string()));
        parts.insert("/Report/StaticResources/SharedResources/BaseThemes/CY24SU10.json".to_string(), b"{\"name\":\"t\"}".to_vec());
        let bytes = pbix::write_package(&parts, None, true).unwrap();
        let dir = std::env::temp_dir().join("openbi_files_test");
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("in.pbit");
        std::fs::write(&f, &bytes).unwrap();

        let mut sim = Sim::new();
        let mut lab = VisualLab::new();
        let mut fl = FileLab::new();
        fl.open(f.to_str().unwrap(), &mut sim, &mut lab);
        assert_eq!(sim.report.pages[0].name, "Vendas");
        assert_eq!(sim.tables[0].name, "Sales");
        let v = &sim.report.pages[0].visuals[0];
        assert!((v.x - 10.0 / 1280.0).abs() < 1e-6);
        assert_eq!(v.def.as_ref().unwrap().wells["Values"][0].name, "Total");
        // move the visual on the page
        sim.report.pages[0].visuals[0].x = 100.0 / 1280.0;
        fl.save_path = dir.join("out.pbix").display().to_string();
        fl.save(&sim, &lab, false);
        assert!(fl.message.starts_with("Salvo"), "{}", fl.message);
        let back = pbix::open(&dir.join("out.pbix")).unwrap();
        assert!(back.problems.is_empty(), "{:?}", back.problems);
        let vc = &back.pages[0].visuals[0];
        assert_eq!(vc["x"], json!(100.0));
        assert_eq!(vc.pointer("/config/layouts/0/position/x"), Some(&json!(100.0)));
        assert_eq!(vc.pointer("/config/layouts/0/position/tabOrder"), Some(&json!(5)));
        assert!(vc.pointer("/config/singleVisual/vcObjects/title").is_some());
        assert_eq!(vc["filters"], json!("[{\"keep\":true}]"));
        assert!(back.part("/Report/StaticResources/SharedResources/BaseThemes/CY24SU10.json").is_some());
        // template: description goes to Metadata
        fl.description = "Modelo de vendas".into();
        fl.save_path = dir.join("out.pbit").display().to_string();
        fl.save(&sim, &lab, true);
        let t = pbix::open(&dir.join("out.pbit")).unwrap();
        assert!(t.part("/DataModel").is_none());
        assert!(t.text("/Metadata").unwrap().contains("Modelo de vendas"));
        // never over the opened file
        fl.save_path = f.display().to_string();
        fl.save(&sim, &lab, true);
        assert!(fl.message.contains("outro nome"));
    }
}
