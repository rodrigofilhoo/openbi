//! Batch 1: the built-in visual catalog (capabilities read from desktop.min.js), its field
//! buckets (dataRoles + conditions) and its format pane (objects), driven by data/visuals.json.

use std::collections::{BTreeMap, HashMap};

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use serde::Deserialize;

use crate::sim::{Selection, Sim, Visual as SimVisual};

#[derive(Deserialize, Clone, Debug)]
pub struct Catalog {
    pub catalog_module: Option<String>,
    pub catalog_line: usize,
    pub visuals: Vec<VisualDef>,
    pub themes: Themes,
}

#[derive(Deserialize, Clone, Debug)]
pub struct VisualDef {
    pub id: String,
    pub title: String,
    pub line: usize,
    pub module: Option<String>,
    pub factory: Option<String>,
    #[serde(default)]
    pub mappings: Vec<String>,
    #[serde(default)]
    pub reduction: Vec<String>,
    pub roles: Vec<Role>,
    #[serde(default)]
    pub conditions: Vec<String>,
    pub cards: Vec<Card>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Role {
    pub name: String,
    pub kind: String,
    pub label: String,
    pub label_en: String,
    pub key: String,
    pub description: String,
    pub required_types: Option<String>,
    pub order: Option<String>,
    pub cartesian: Option<String>,
    #[serde(default)]
    pub no_join: bool,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Card {
    pub name: String,
    pub label: String,
    pub properties: Vec<Prop>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Prop {
    pub name: String,
    pub kind: String,
    #[serde(rename = "type")]
    pub ty: Option<String>,
    pub label: String,
    pub from: Option<String>,
    pub condition: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Themes {
    pub base: BaseTheme,
    #[serde(rename = "builtIn")]
    pub built_in: Vec<BuiltInTheme>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct BaseTheme {
    pub name: String,
    #[serde(rename = "dataColors")]
    pub data_colors: Vec<String>,
    pub foreground: String,
    pub background: String,
    pub minimum: String,
    pub center: String,
    pub maximum: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct BuiltInTheme {
    pub file: String,
    pub name: Option<String>,
    #[serde(rename = "dataColors")]
    pub data_colors: Vec<String>,
}

/// Order of `PowerBIConstants.BuiltInReportThemeNames` (Microsoft.PowerBI.Client.Shared.dll).
/// The second value is the file name the constant points to ("Executive" -> "NewExecutive").
pub const BUILT_IN_REPORT_THEME_NAMES: &[(&str, &str)] = &[
    ("Bloom", "Bloom"), ("CityPark", "CityPark"), ("Classic", "Classic"), ("Classroom", "Classroom"),
    ("ColorblindSafe", "ColorblindSafe"), ("Custom", "Custom"), ("Default", "Default"), ("Divergent", "Divergent"),
    ("Electric", "Electric"), ("Executive", "NewExecutive"), ("Frontier", "Frontier"), ("HighContrast", "HighContrast"),
    ("Highrise", "Highrise"), ("Innovate", "Innovate"), ("Solar", "Solar"), ("Storm", "Storm"), ("Sunset", "Sunset"),
    ("Temperature", "Temperature"), ("Tidal", "Tidal"), ("Twilight", "Twilight"),
];

/// Position of a bundled theme file in the BuiltInReportThemeNames list, or None for files the
/// constant doesn't name (Accessible*, CopilotDefault...).
pub fn built_in_rank(file: &str) -> Option<usize> {
    let stem = file.rsplit(['/', '\\']).next().unwrap_or(file).trim_end_matches(".json");
    BUILT_IN_REPORT_THEME_NAMES.iter().position(|(_, f)| f.eq_ignore_ascii_case(stem))
}

/// Reads a theme file the way ExplorationThemeRibbonActorHostService.BrowseForTheme (IL RVA 0x27bf8)
/// does: the whole text is read; any failure becomes the "import failed" message with the file name.
/// The report side then takes `name` and `dataColors` from the JSON.
pub fn import_theme_file(path: &str) -> Result<BuiltInTheme, String> {
    let file = std::path::Path::new(path).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_else(|| path.to_string());
    let fail = || format!("Falha ao importar o tema: não foi possível ler \"{file}\" como tema JSON.");
    let text = std::fs::read_to_string(path).map_err(|_| fail())?;
    import_theme_text(&text, &file).ok_or_else(fail)
}

pub fn import_theme_text(text: &str, file: &str) -> Option<BuiltInTheme> {
    let v: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let obj = v.as_object()?;
    let colors: Vec<String> = obj.get("dataColors").and_then(|d| d.as_array())
        .map(|a| a.iter().filter_map(|c| c.as_str().map(String::from)).collect()).unwrap_or_default();
    let name = obj.get("name").and_then(|n| n.as_str()).map(String::from);
    Some(BuiltInTheme { file: file.to_string(), name: Some(name.unwrap_or_else(|| file.trim_end_matches(".json").to_string())), data_colors: colors })
}

pub fn load() -> Catalog {
    serde_json::from_str(include_str!("../data/visuals.json")).expect("data/visuals.json is valid")
}

pub fn hex(s: &str) -> Color32 {
    let s = s.trim_start_matches('#');
    if s.len() < 6 {
        return Color32::GRAY;
    }
    let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(128);
    Color32::from_rgb(p(0), p(2), p(4))
}

/// One field the person can drop into a bucket.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub table: String,
    pub name: String,
    pub numeric: bool,
    pub measure: bool,
}

impl Field {
    pub fn label(&self) -> String {
        if self.measure {
            self.name.clone()
        } else if self.numeric {
            format!("Soma de {}", self.name) // implicit aggregation of a numeric column in a Measure bucket
        } else {
            self.name.clone()
        }
    }
}

/// Bucket acceptance, from the role's `kind` and `requiredTypes` (see docs/lote1/02).
pub fn accepts(role: &Role, f: &Field) -> Result<(), String> {
    let needs_numeric = role.required_types.as_deref().map(|t| t.contains("numeric") || t.contains("integer")).unwrap_or(false);
    match role.kind.as_str() {
        "Grouping" if f.measure => return Err(format!("\"{}\" é um agrupamento: só aceita colunas, não medidas", role.label)),
        "Measure" if !f.measure && !f.numeric => return Err(format!("\"{}\" é de medida: a coluna de texto/data não pode ser agregada aqui", role.label)),
        _ => {}
    }
    if needs_numeric && !f.numeric && !f.measure {
        return Err(format!("\"{}\" exige tipo numérico (requiredTypes)", role.label));
    }
    Ok(())
}

/// A condition alternative: role -> (min, max).
pub type Alternative = HashMap<String, (Option<u32>, Option<u32>)>;

/// Parses a `conditions` literal as written in the capabilities (`[ { Rows: { min: 1 }, ... } ]`).
pub fn parse_conditions(src: &str) -> Option<Vec<Alternative>> {
    let mut quoted = String::with_capacity(src.len() + 32);
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let mut j = i;
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            if j < chars.len() && chars[j] == ':' {
                quoted.push('"');
                quoted.push_str(&word);
                quoted.push('"');
            } else {
                return None; // an expression, not a literal
            }
            continue;
        }
        quoted.push(c);
        i += 1;
    }
    let v: serde_json::Value = serde_json::from_str(&quoted).ok()?;
    let mut out = vec![];
    for alt in v.as_array()? {
        let mut a = Alternative::new();
        for (role, r) in alt.as_object()? {
            let min = r.get("min").and_then(|x| x.as_u64()).map(|x| x as u32);
            let max = r.get("max").and_then(|x| x.as_u64()).map(|x| x as u32);
            a.insert(role.clone(), (min, max));
        }
        out.push(a);
    }
    Some(out)
}

/// Which mapping (and alternative) the current bucket counts satisfy: the first match wins.
pub fn active_mapping(conds: &[String], counts: &HashMap<String, u32>) -> Option<(usize, usize)> {
    for (mi, c) in conds.iter().enumerate() {
        let Some(alts) = parse_conditions(c) else { continue };
        for (ai, alt) in alts.iter().enumerate() {
            let ok = alt.iter().all(|(role, (min, max))| {
                let n = counts.get(role).copied().unwrap_or(0);
                min.map(|m| n >= m).unwrap_or(true) && max.map(|m| n <= m).unwrap_or(true)
            });
            if ok {
                return Some((mi, ai));
            }
        }
    }
    None
}

/// Largest number of fields a role can hold across all alternatives (None = no limit).
pub fn role_max(conds: &[String], role: &str) -> Option<u32> {
    let mut best: Option<u32> = Some(0);
    let mut any = false;
    for c in conds {
        let Some(alts) = parse_conditions(c) else { return None };
        for alt in alts {
            any = true;
            match alt.get(role) {
                Some((_, Some(m))) => best = best.map(|b| b.max(*m)),
                _ => return None,
            }
        }
    }
    if any { best } else { None }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropVal {
    Bool(bool),
    Num(f64),
    Color(Color32),
    Text(String),
}

// ---------------- report canvas: visual containers (flow traced in docs/fluxo-novo-visual.md) ----------------

/// Page size of the default 16:9 report page, in report pixels.
pub const PAGE_W: f32 = 1280.0;
pub const PAGE_H: f32 = 720.0;
/// desktop.min.js module 227946: `Mb` (300) and `Jr` (300) cap a new visual's width/height,
/// `b3` (10) is `autoLayoutVisualPadding`.
pub const NEW_VISUAL_MAX_W: f32 = 300.0;
pub const NEW_VISUAL_MAX_H: f32 = 300.0;
pub const AUTO_LAYOUT_PADDING: f32 = 10.0;
/// `new LayoutInsertionHelper(150, 150)`: an empty space must be at least 150 x 150.
pub const EMPTY_SPACE_MIN: f32 = 150.0;
/// `DefaultVisualPosition = { x: 100, y: 100, width: 300, height: 300 }` (module of l. 67904).
pub const DEFAULT_VISUAL_POSITION: Rc = Rc { x: 100.0, y: 100.0, w: 300.0, h: 300.0 };
/// `addEmptyVisualContainer`: `visualType ?? N.columnChart.name` (the stacked column chart).
pub const DEFAULT_NEW_VISUAL_TYPE: &str = "columnChart";
/// CanvasDisplayUtility.getAutoLayoutVisualVCHeader (desktop.min.js l. 68197): 0 when the report uses the
/// stylable visual header (or the layout insets the header), else module 227946 `OJ` = 20.
pub const VC_HEADER_OJ: f32 = 20.0;
pub fn vc_header_offset(stylable_header: bool) -> f32 {
    if stylable_header { 0.0 } else { VC_HEADER_OJ }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rc {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

fn intersect(a: &Rc, b: &Rc) -> Option<Rc> {
    let x0 = a.x.max(b.x);
    let x1 = (a.x + a.w).min(b.x + b.w);
    let y0 = a.y.max(b.y);
    let y1 = (a.y + a.h).min(b.y + b.h);
    if x0 <= x1 && y0 <= y1 { Some(Rc { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }) } else { None }
}

fn touches(a: &Rc, b: &Rc) -> bool {
    !(b.x > a.x + a.w || b.x + b.w < a.x || b.y > a.y + a.h || b.y + b.h < a.y)
}

/// LayoutInsertionHelper.splitRectangleOnIntersection: the parts of `e` above, below, left and right of `t`.
fn split(e: &Rc, t: &Rc) -> Vec<Rc> {
    match intersect(e, t) {
        None => vec![*e],
        Some(i) => [
            Rc { x: e.x, y: e.y, w: e.w, h: i.y - e.y },
            Rc { x: e.x, y: i.y + i.h, w: e.w, h: e.y + e.h - (i.y + i.h) },
            Rc { x: e.x, y: i.y, w: i.x - e.x, h: i.h },
            Rc { x: i.x + i.w, y: i.y, w: e.x + e.w - (i.x + i.w), h: i.h },
        ]
        .into_iter()
        .filter(|r| r.w > 0.0 && r.h > 0.0)
        .collect(),
    }
}

/// LayoutInsertionHelper.extendRect: grow a free rectangle into free neighbours above/below of at least its width.
fn extend(e: Rc, all: &[Rc]) -> Rc {
    let mut grown = None;
    for o in all {
        if *o == e {
            continue;
        }
        let (mut above, mut below) = (false, false);
        if touches(o, &e) {
            above = o.y + o.h == e.y;
            below = o.y == e.y + e.h;
        }
        if o.w < e.w {
            continue;
        }
        let cand = if below {
            Some(Rc { x: e.x, y: e.y, w: e.w, h: e.h + o.h })
        } else if above {
            Some(Rc { x: e.x, y: o.y, w: e.w, h: e.h + o.h })
        } else {
            None
        };
        if let Some(t) = cand {
            if intersect(&t, o).map(|n| n.w == t.w).unwrap_or(false) {
                grown = Some(t);
            }
        }
    }
    match grown {
        Some(g) => extend(g, all),
        None => e,
    }
}

/// LayoutInsertionHelper.getEmptySpaces(page, occupied). With nothing on the page it returns nothing
/// (`getNonOverlapingRects` returns [] for an empty list), so the default position is used.
pub fn empty_spaces(page: Rc, occupied: &[Rc]) -> Vec<Rc> {
    if occupied.is_empty() {
        return vec![];
    }
    let mut free = vec![page];
    for a in occupied {
        free = free.iter().flat_map(|t| split(t, a)).collect();
    }
    free.iter()
        .filter(|r| r.w >= EMPTY_SPACE_MIN)
        .map(|r| extend(*r, &free))
        .filter(|r| r.h >= EMPTY_SPACE_MIN)
        .collect()
}

/// getEmptyRawCanvasSpaces: first empty space, capped at 300 x 300, inset by the padding.
/// The original then runs getLayoutForNewVisualContainerWithRects to fit it between neighbours;
/// here that step is reduced to "at least 150 x 150 and inside the page" (simplified).
pub fn new_visual_rect(occupied: &[Rc]) -> Rc {
    new_visual_rect_with(occupied, false)
}

pub fn new_visual_rect_with(occupied: &[Rc], stylable_header: bool) -> Rc {
    let page = Rc { x: 0.0, y: 0.0, w: PAGE_W, h: PAGE_H };
    let rounded: Vec<Rc> = occupied.iter().map(|r| Rc { x: r.x.round(), y: r.y.round(), w: r.w.round(), h: r.h.round() }).collect();
    let Some(mut e) = empty_spaces(page, &rounded).into_iter().next() else { return DEFAULT_VISUAL_POSITION };
    e.h = e.h.min(NEW_VISUAL_MAX_H);
    e.w = e.w.min(NEW_VISUAL_MAX_W);
    e.x += AUTO_LAYOUT_PADDING;
    e.y += vc_header_offset(stylable_header);
    e.w -= 2.0 * AUTO_LAYOUT_PADDING;
    e.h -= 2.0 * AUTO_LAYOUT_PADDING;
    e.w = e.w.max(EMPTY_SPACE_MIN);
    e.h = e.h.max(EMPTY_SPACE_MIN);
    e.x = e.x.clamp(0.0, PAGE_W - e.w);
    e.y = e.y.clamp(0.0, PAGE_H - e.h);
    e
}

/// One visual container: `config.singleVisual` (visualType, projections, objects) plus its layout.
#[derive(Clone, Debug, PartialEq)]
pub struct Container{
    pub name: String,
    pub visual_type: String,
    pub pos: Rc,
    pub z: i32,
    pub tab_order: i32,
    /// query projections by role (dataRole name -> fields, in order)
    pub wells: HashMap<String, Vec<Field>>,
    /// `objects`: card -> property -> value (one instance, no selector)
    pub objects: BTreeMap<String, BTreeMap<String, PropVal>>,
    /// VisualAuthoringCore `conversionSourceContext`: the type and projections before the first
    /// conversion, so A -> B -> A gives the fields back. Cleared by any field edit.
    pub conversion_source: Option<(String, HashMap<String, Vec<Field>>)>,
    /// `singleVisual.autoSelectVisualType`, cleared by persistProperties and by a finished convert.
    pub auto_select: bool,
}

impl Container {
    pub fn prop(&self, card: &str, prop: &str) -> Option<&PropVal> {
        self.objects.get(card).and_then(|c| c.get(prop))
    }
    pub fn bool_prop(&self, card: &str, prop: &str, default: bool) -> bool {
        match self.prop(card, prop) {
            Some(PropVal::Bool(b)) => *b,
            _ => default,
        }
    }
    fn counts(&self) -> HashMap<String, u32> {
        self.wells.iter().map(|(k, v)| (k.clone(), v.len() as u32)).collect()
    }
}

/// Where a role's field goes when converting: same role name first, then the first role whose
/// kind takes it and still has room (VisualAuthoringCore.convert orders roles by preference;
/// the exact preference rules in getConversionExprRoleList were not read: simplified).
pub fn convert_wells(source: &HashMap<String, Vec<Field>>, source_def: Option<&VisualDef>, target: &VisualDef) -> HashMap<String, Vec<Field>> {
    let mut out: HashMap<String, Vec<Field>> = HashMap::new();
    if target.roles.is_empty() {
        return out; // `_.isEmpty(e.dataRoles)` -> query = undefined
    }
    let room = |out: &HashMap<String, Vec<Field>>, r: &Role| role_max(&target.conditions, &r.name).map(|m| (out.get(&r.name).map(|v| v.len()).unwrap_or(0) as u32) < m).unwrap_or(true);
    let mut order: Vec<&String> = source.keys().collect();
    // keep the source visual's role order (displayOrder) so the axis goes before the legend
    if let Some(d) = source_def {
        order.sort_by_key(|k| d.roles.iter().position(|r| &r.name == *k).unwrap_or(usize::MAX));
    }
    let mut leftovers = vec![];
    for k in order {
        for f in &source[k] {
            match target.roles.iter().find(|r| &r.name == k) {
                Some(r) if accepts(r, f).is_ok() && room(&out, r) => out.entry(r.name.clone()).or_default().push(f.clone()),
                _ => leftovers.push(f.clone()),
            }
        }
    }
    for f in leftovers {
        let want_measure = f.measure || f.numeric;
        let pick = target
            .roles
            .iter()
            .filter(|r| r.name != "Tooltips")
            .filter(|r| if want_measure { r.kind != "Grouping" } else { r.kind != "Measure" })
            .find(|r| accepts(r, &f).is_ok() && room(&out, r));
        if let Some(r) = pick {
            out.entry(r.name.clone()).or_default().push(f);
        }
    }
    out
}

// ---------------- saved definition (explorationSerializer.serializeVisualContainerConfig shape) ----------------

fn literal(v: &PropVal) -> serde_json::Value {
    // Power BI literal encoding (true / 12D / 'text'); the encoder itself wasn't read: inferred.
    let lit = |s: String| serde_json::json!({ "expr": { "Literal": { "Value": s } } });
    match v {
        PropVal::Bool(b) => lit(b.to_string()),
        PropVal::Num(n) => lit(format!("{n}D")),
        PropVal::Text(s) => lit(format!("'{}'", s.replace('\'', "''"))),
        PropVal::Color(c) => serde_json::json!({ "solid": { "color": lit(format!("'#{:02X}{:02X}{:02X}'", c.r(), c.g(), c.b())) } }),
    }
}

fn unliteral(v: &serde_json::Value) -> Option<PropVal> {
    if let Some(c) = v.pointer("/solid/color/expr/Literal/Value").and_then(|s| s.as_str()) {
        return Some(PropVal::Color(hex(c.trim_matches('\''))));
    }
    let s = v.pointer("/expr/Literal/Value")?.as_str()?;
    Some(if s == "true" || s == "false" {
        PropVal::Bool(s == "true")
    } else if let Some(n) = s.strip_suffix('D').and_then(|n| n.parse().ok()) {
        PropVal::Num(n)
    } else {
        PropVal::Text(s.trim_matches('\'').replace("''", "'"))
    })
}

/// queryRef of a projection: `Table.Column`, `Sum(Table.Column)` for an aggregated column, `Table.Measure`.
pub fn query_ref(f: &Field, role: &Role) -> String {
    if !f.measure && f.numeric && role.kind != "Grouping" {
        format!("Sum({}.{})", f.table, f.name)
    } else {
        format!("{}.{}", f.table, f.name)
    }
}

pub fn serialize_container(c: &Container, def: Option<&VisualDef>) -> serde_json::Value {
    let mut projections = serde_json::Map::new();
    let mut from: Vec<String> = vec![];
    let mut select = vec![];
    let roles: Vec<Role> = def.map(|d| d.roles.clone()).unwrap_or_default();
    for r in &roles {
        let Some(fs) = c.wells.get(&r.name).filter(|v| !v.is_empty()) else { continue };
        let mut list = vec![];
        for f in fs {
            let qr = query_ref(f, r);
            list.push(serde_json::json!({ "queryRef": qr }));
            if !from.contains(&f.table) {
                from.push(f.table.clone());
            }
            let src = serde_json::json!({ "Expression": { "SourceRef": { "Source": f.table.to_lowercase() } }, "Property": f.name });
            let item = if f.measure {
                serde_json::json!({ "Measure": src, "Name": qr })
            } else if qr.starts_with("Sum(") {
                serde_json::json!({ "Aggregation": { "Expression": { "Column": src }, "Function": 0 }, "Name": qr })
            } else {
                serde_json::json!({ "Column": src, "Name": qr })
            };
            if !select.contains(&item) {
                select.push(item);
            }
        }
        projections.insert(r.name.clone(), serde_json::Value::Array(list));
    }
    let mut objects = serde_json::Map::new();
    for (card, props) in &c.objects {
        let mut p = serde_json::Map::new();
        for (k, v) in props {
            p.insert(k.clone(), literal(v));
        }
        objects.insert(card.clone(), serde_json::json!([{ "properties": p }]));
    }
    let mut single = serde_json::json!({
        "visualType": c.visual_type,
        "projections": projections,
        "prototypeQuery": {
            "Version": 2,
            "From": from.iter().map(|t| serde_json::json!({ "Name": t.to_lowercase(), "Entity": t, "Type": 0 })).collect::<Vec<_>>(),
            "Select": select
        },
        "objects": objects
    });
    if c.auto_select {
        single["autoSelectVisualType"] = serde_json::Value::Bool(true);
    }
    let position = serde_json::json!({ "x": c.pos.x, "y": c.pos.y, "z": c.z, "width": c.pos.w, "height": c.pos.h, "tabOrder": c.tab_order });
    serde_json::json!({
        "x": c.pos.x, "y": c.pos.y, "z": c.z, "width": c.pos.w, "height": c.pos.h,
        "config": { "name": c.name, "layouts": [{ "id": 0, "position": position }], "singleVisual": single }
    })
}

pub fn deserialize_container(v: &serde_json::Value, cat: &Catalog, fields: &[Field]) -> Option<Container> {
    let cfg = v.get("config")?;
    let single = cfg.get("singleVisual")?;
    let visual_type = single.get("visualType")?.as_str()?.to_string();
    let pos = cfg.pointer("/layouts/0/position")?;
    let n = |k: &str| pos.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32;
    let mut wells: HashMap<String, Vec<Field>> = HashMap::new();
    if let Some(p) = single.get("projections").and_then(|p| p.as_object()) {
        for (role, list) in p {
            for item in list.as_array().into_iter().flatten() {
                let Some(qr) = item.get("queryRef").and_then(|q| q.as_str()) else { continue };
                let inner = qr.strip_prefix("Sum(").and_then(|s| s.strip_suffix(')')).unwrap_or(qr);
                let Some((t, name)) = inner.split_once('.') else { continue };
                let f = fields.iter().find(|f| f.table == t && f.name == name).cloned().unwrap_or(Field { table: t.into(), name: name.into(), numeric: qr.starts_with("Sum("), measure: false });
                wells.entry(role.clone()).or_default().push(f);
            }
        }
    }
    let mut objects: BTreeMap<String, BTreeMap<String, PropVal>> = BTreeMap::new();
    if let Some(o) = single.get("objects").and_then(|o| o.as_object()) {
        for (card, inst) in o {
            if let Some(props) = inst.pointer("/0/properties").and_then(|p| p.as_object()) {
                for (k, val) in props {
                    if let Some(pv) = unliteral(val) {
                        objects.entry(card.clone()).or_default().insert(k.clone(), pv);
                    }
                }
            }
        }
    }
    let _ = cat;
    Some(Container {
        name: cfg.get("name").and_then(|s| s.as_str()).unwrap_or("visual").to_string(),
        visual_type,
        pos: Rc { x: n("x"), y: n("y"), w: n("width"), h: n("height") },
        z: n("z") as i32,
        tab_order: n("tabOrder") as i32,
        wells,
        objects,
        conversion_source: None,
        auto_select: single.get("autoSelectVisualType").and_then(|b| b.as_bool()).unwrap_or(false),
    })
}

pub struct VisualLab {
    pub cat: Catalog,
    /// section.visualContainers
    pub containers: Vec<Container>,
    /// selectionService: the one selected container (selectCanvasItem, Single)
    pub sel: Option<usize>,
    pub held: Option<Field>,
    pub message: String,
    pub theme: usize, // 0 = base theme, then built-in themes
    pub filter: String,
    pub theme_path: String,
    pub next_id: u32,
    pub log: Vec<String>,
    /// visualContainerOptions.useStylableHeader (changes the y offset of a new visual)
    pub stylable_header: bool,
    /// View > Snap to grid (ReportSettings snapToGrid, false by default)
    pub snap_to_grid: bool,
    drag: Option<Drag>,
    /// what the last sync_in read from the page, to know whether to write back
    pulled: Vec<Container>,
    pulled_sel: Option<usize>,
    pulled_page: usize,
}

impl VisualLab {
    /// Theme indexes in menu order: built-ins in BuiltInReportThemeNames order, then the other bundled
    /// files, then imported ones (index into `cat.themes.built_in` + 1).
    pub fn theme_order(&self) -> Vec<usize> {
        let mut idx: Vec<usize> = (0..self.cat.themes.built_in.len()).collect();
        idx.sort_by_key(|&i| (built_in_rank(&self.cat.themes.built_in[i].file).unwrap_or(usize::MAX), i));
        idx.into_iter().map(|i| i + 1).collect()
    }

    pub fn import_theme(&mut self) {
        match import_theme_file(self.theme_path.trim()) {
            Ok(t) => {
                self.message = format!("Tema \"{}\" importado ({} cores).", t.name.clone().unwrap_or_default(), t.data_colors.len());
                self.cat.themes.built_in.push(t);
                self.theme = self.cat.themes.built_in.len();
            }
            Err(e) => self.message = e,
        }
    }

    pub fn new() -> Self {
        Self {
            cat: load(),
            containers: vec![],
            sel: None,
            held: None,
            message: "Clique em \"Novo visual\" (Inserir > Novo visual) ou num tipo da lista para pôr um visual no canvas.".into(),
            theme: 0,
            filter: String::new(),
            theme_path: String::new(),
            next_id: 1,
            log: vec![],
            stylable_header: false,
            snap_to_grid: false,
            drag: None,
            pulled: vec![],
            pulled_sel: None,
            pulled_page: 0,
        }
    }

    fn trace(&mut self, s: String) {
        self.log.push(s);
        if self.log.len() > 8 {
            self.log.remove(0);
        }
    }

    pub fn def(&self, id: &str) -> Option<&VisualDef> {
        self.cat.visuals.iter().find(|v| v.id == id)
    }

    /// The type shown in the panes: the selected container's, else the default new-visual type.
    pub fn visual(&self) -> &VisualDef {
        let id = self.sel.map(|i| self.containers[i].visual_type.as_str()).unwrap_or(DEFAULT_NEW_VISUAL_TYPE);
        self.def(id).unwrap_or(&self.cat.visuals[0])
    }

    pub fn current(&self) -> Option<&Container> {
        self.sel.and_then(|i| self.containers.get(i))
    }

    fn current_mut(&mut self) -> Option<&mut Container> {
        self.sel.and_then(|i| self.containers.get_mut(i))
    }

    pub fn palette(&self) -> Vec<Color32> {
        let list = if self.theme == 0 { &self.cat.themes.base.data_colors } else { &self.cat.themes.built_in[self.theme - 1].data_colors };
        let v: Vec<Color32> = list.iter().map(|c| hex(c)).collect();
        if v.is_empty() { vec![Color32::from_rgb(0x11, 0x8D, 0xFF)] } else { v }
    }

    pub fn theme_name(&self) -> String {
        if self.theme == 0 {
            format!("Base {}", self.cat.themes.base.name)
        } else {
            let t = &self.cat.themes.built_in[self.theme - 1];
            t.name.clone().unwrap_or_else(|| t.file.clone())
        }
    }

    /// ExploreCanvasRibbonActor `insertVisual` -> channel bYR -> DesktopExplorationComponent.onAddVisualContainer
    /// -> addVisualContainerToCanvas -> VisualAuthoringService.addEmptyVisualContainer -> createVisualFromConfig.
    pub fn insert_visual(&mut self, visual_type: Option<&str>) -> usize {
        let ty = visual_type.unwrap_or(DEFAULT_NEW_VISUAL_TYPE).to_string();
        let occupied: Vec<Rc> = self.containers.iter().map(|c| c.pos).collect();
        let pos = new_visual_rect_with(&occupied, self.stylable_header);
        // getZIndexForNewCanvasItem: max z + 1 (0 on an empty page)
        let z = self.containers.iter().map(|c| c.z).max().map(|m| m + 1).unwrap_or(0);
        let tab_order = self.containers.iter().map(|c| c.tab_order).max().map(|m| m + 1).unwrap_or(0);
        let name = format!("{:020x}", (self.next_id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 4);
        self.next_id += 1;
        self.containers.push(Container {
            name,
            visual_type: ty.clone(),
            pos,
            z,
            tab_order,
            wells: HashMap::new(),
            objects: BTreeMap::new(),
            conversion_source: None,
            auto_select: visual_type.is_none() && false, // only with onObject + "suggest visual" setting
        });
        let i = self.containers.len() - 1;
        self.select(Some(i));
        let title = self.def(&ty).map(|d| d.title.clone()).unwrap_or(ty.clone());
        self.message = format!("Visual \"{title}\" criado e selecionado em x={:.0} y={:.0} ({:.0}×{:.0}).", pos.x, pos.y, pos.w, pos.h);
        self.trace(format!("addEmptyVisualContainer({ty}) -> push em section.visualContainers -> selectCanvasItem"));
        i
    }

    /// M.qN.selectCanvasItem / unselect: the panes always read the selected container.
    pub fn select(&mut self, i: Option<usize>) {
        if self.sel != i {
            self.sel = i;
            self.held = None;
            if let Some(c) = self.current() {
                let s = format!("seleção -> {} ({}): painéis leem config.singleVisual deste visual", c.name.get(c.name.len().saturating_sub(6)..).unwrap_or(""), c.visual_type);
                let m = format!("Visual {} selecionado: buckets e formatação são os dele.", c.visual_type);
                self.trace(s);
                self.message = m;
            }
        }
    }

    /// VisualTypesService.performSelectVisualTypeAction: with a visual selected it converts it
    /// (channel nfc -> onVisualConversion -> convert); without one it adds a new visual (channel bYR).
    pub fn pick_visual_type(&mut self, idx: usize) {
        let target = self.cat.visuals[idx].clone();
        let Some(i) = self.sel else {
            self.insert_visual(Some(&target.id));
            return;
        };
        let c = self.containers[i].clone();
        if c.visual_type == target.id {
            return;
        }
        let (src_type, src_wells) = c.conversion_source.clone().unwrap_or((c.visual_type.clone(), c.wells.clone()));
        let src_def = self.def(&src_type).cloned();
        let wells = convert_wells(&src_wells, src_def.as_ref(), &target);
        let c = &mut self.containers[i];
        c.conversion_source = Some((src_type, src_wells));
        c.visual_type = target.id.clone();
        c.wells = wells;
        c.auto_select = false;
        self.message = format!("Tipo alterado para \"{}\". Campos remapeados por papel; a formatação (objects) foi mantida.", target.title);
        self.trace(format!("convert -> {} (conversionSourceContext guardado)", target.id));
    }

    pub fn drop_into(&mut self, role: &Role, f: Field) {
        if let Err(e) = accepts(role, &f) {
            self.message = e;
            return;
        }
        let conds = self.visual().conditions.clone();
        let Some(c) = self.current() else { return };
        let cur = c.wells.get(&role.name).map(|v| v.len() as u32).unwrap_or(0);
        let mut counts = c.counts();
        if let Some(max) = role_max(&conds, &role.name) {
            if cur >= max {
                self.message = format!("\"{}\" aceita no máximo {} campo(s) em todas as condições do visual", role.label, max);
                return;
            }
        }
        counts.insert(role.name.clone(), cur + 1);
        self.message = if !conds.is_empty() && active_mapping(&conds, &counts).is_none() {
            format!("Com esse campo em \"{}\", nenhuma condição de dataViewMappings é satisfeita; o Power BI não renderizaria o visual", role.label)
        } else {
            format!("{} -> {} ({})", f.label(), role.label, role.name)
        };
        let label = f.label();
        if let Some(c) = self.current_mut() {
            c.wells.entry(role.name.clone()).or_default().push(f);
            c.conversion_source = None; // clearConversionSourceContext on a field edit
        }
        self.trace(format!("addFieldInRole({}) -> query.projections; notifyVisualContainers -> nova consulta", role.name));
        let _ = label;
    }

    fn remove_field(&mut self, role: &str, i: usize) {
        if let Some(c) = self.current_mut() {
            if let Some(v) = c.wells.get_mut(role) {
                if i < v.len() {
                    v.remove(i);
                }
            }
            c.conversion_source = None;
        }
        self.trace(format!("removeProjection({role}) -> nova consulta"));
    }

    /// VisualAuthoringOperationsService.persistProperties: write into singleVisual.objects, clear
    /// autoSelectVisualType, then raise the change so the visual re-renders.
    fn persist(&mut self, card: &str, prop: &str, v: PropVal) {
        if let Some(c) = self.current_mut() {
            c.objects.entry(card.to_string()).or_default().insert(prop.to_string(), v);
            c.auto_select = false;
        }
        self.trace(format!("persistProperties({card}.{prop}) -> objects; propriedade alterada -> re-render"));
    }

    pub fn delete_selected(&mut self) {
        if let Some(i) = self.sel.take() {
            let c = self.containers.remove(i);
            self.message = format!("Visual {} removido.", c.visual_type);
            self.trace("deleteSelectedVisuals".into());
        }
    }

    pub fn fields(sim: &Sim) -> Vec<Field> {
        let mut out = vec![];
        for t in &sim.tables {
            for m in &t.measures {
                out.push(Field { table: t.name.clone(), name: m.name.clone(), numeric: true, measure: true });
            }
            for c in &t.columns {
                let numeric = c.data_type.to_ascii_lowercase().contains("number") || c.data_type.to_ascii_lowercase().contains("decimal");
                out.push(Field { table: t.name.clone(), name: c.name.clone(), numeric, measure: false });
            }
        }
        out
    }

    pub fn report_json(&self) -> serde_json::Value {
        let vcs: Vec<serde_json::Value> = self.containers.iter().map(|c| serialize_container(c, self.def(&c.visual_type))).collect();
        serde_json::json!({ "sections": [{ "name": "ReportSection", "displayName": "Página 1", "width": PAGE_W, "height": PAGE_H, "visualContainers": vcs }] })
    }

    pub fn report_path() -> std::path::PathBuf {
        std::env::current_dir().unwrap_or_default().join("open-bi-report.json")
    }

    pub fn save_report(&mut self) {
        let p = Self::report_path();
        match std::fs::write(&p, serde_json::to_string_pretty(&self.report_json()).unwrap_or_default()) {
            Ok(_) => self.message = format!("Definição de {} visual(is) salva em {}", self.containers.len(), p.display()),
            Err(e) => self.message = format!("Não foi possível salvar: {e}"),
        }
        self.trace("serializeVisualContainerConfig x N -> arquivo".into());
    }

    pub fn load_report_text(&mut self, text: &str, fields: &[Field]) -> Result<usize, String> {
        let v: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let list = v.pointer("/sections/0/visualContainers").and_then(|l| l.as_array()).ok_or("sem sections[0].visualContainers")?;
        let cs: Vec<Container> = list.iter().filter_map(|c| deserialize_container(c, &self.cat, fields)).collect();
        let n = cs.len();
        self.containers = cs;
        self.sel = None;
        Ok(n)
    }

    pub fn open_report(&mut self, sim: &Sim) {
        let p = Self::report_path();
        let fields = Self::fields(sim);
        self.message = match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| self.load_report_text(&t, &fields)) {
            Ok(n) => format!("{n} visual(is) restaurado(s) de {}", p.display()),
            Err(e) => format!("Não foi possível restaurar: {e}"),
        };
        self.trace("deserialize visualContainers -> canvas".into());
    }

    // ---------------- panels ----------------

    pub fn catalog_panel(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("Visualizações").strong().size(14.0));
        ui.label(egui::RichText::new(format!("{} tipos · desktop.min.js, módulo {} (l. {})", self.cat.visuals.len(), self.cat.catalog_module.clone().unwrap_or_default(), self.cat.catalog_line)).size(10.5).color(Color32::from_gray(110)));
        let hint = if self.sel.is_some() { "Com um visual selecionado, clicar num tipo converte esse visual." } else { "Sem seleção, clicar num tipo cria um visual novo." };
        ui.label(egui::RichText::new(hint).size(10.5).color(Color32::from_rgb(0x2E, 0x6B, 0x3F)));
        ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("filtrar…").desired_width(f32::INFINITY));
        ui.separator();
        let mut pick = None;
        let cur = self.current().map(|c| c.visual_type.clone());
        egui::ScrollArea::vertical().id_salt("vis_list").show(ui, |ui| {
            let f = self.filter.to_lowercase();
            for (i, v) in self.cat.visuals.iter().enumerate() {
                if !f.is_empty() && !v.title.to_lowercase().contains(&f) && !v.id.to_lowercase().contains(&f) {
                    continue;
                }
                let sel = cur.as_deref() == Some(v.id.as_str());
                let r = ui.selectable_label(sel, egui::RichText::new(&v.title).size(12.5)).on_hover_text(format!("{}\nbuckets: {}\ncartões de formatação: {}", v.id, v.roles.len(), v.cards.len()));
                if r.clicked() {
                    pick = Some(i);
                }
            }
        });
        if let Some(i) = pick {
            self.pick_visual_type(i);
        }
    }

    pub fn fields_panel(&mut self, ui: &mut egui::Ui, sim: &Sim) {
        ui.label(egui::RichText::new("Campos (buckets)").strong().size(14.0));
        let Some(c) = self.current().cloned() else {
            ui.label(egui::RichText::new("Nenhum visual selecionado. Selecione um visual no canvas: o painel mostra os buckets (dataRoles) do tipo dele.").size(11.5).color(Color32::from_gray(110)));
            ui.label(egui::RichText::new(&self.message).size(11.0));
            return;
        };
        let v = self.visual().clone();
        ui.label(egui::RichText::new(format!("{} · fábrica {} · módulo {}", v.id, v.factory.clone().unwrap_or_default(), v.module.clone().unwrap_or_default())).size(10.5).color(Color32::from_gray(110)));
        ui.separator();
        if v.roles.is_empty() {
            ui.label(egui::RichText::new("Este visual não declara dataRoles no módulo da fábrica (recebe conteúdo pelo painel de formatação).").size(11.5).color(Color32::from_gray(110)));
        }
        let mut drop: Option<Role> = None;
        let mut remove: Option<(String, usize)> = None;
        for r in &v.roles {
            let filled = c.wells.get(&r.name).cloned().unwrap_or_default();
            let max = role_max(&v.conditions, &r.name);
            let frame = egui::Frame::default()
                .fill(if self.held.as_ref().map(|f| accepts(r, f).is_ok()).unwrap_or(false) { Color32::from_rgb(0xE8, 0xF2, 0xFD) } else { Color32::from_gray(250) })
                .stroke(Stroke::new(1.0, Color32::from_gray(214)))
                .corner_radius(4)
                .inner_margin(6.0);
            let resp = frame
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&r.label).strong());
                        ui.label(egui::RichText::new(format!("{} · {}{}", r.name, r.kind, max.map(|m| format!(" · máx {m}")).unwrap_or_default())).size(10.5).color(Color32::from_gray(120)));
                    });
                    if filled.is_empty() {
                        ui.label(egui::RichText::new("Adicionar campos de dados aqui").italics().size(11.0).color(Color32::from_gray(150)));
                    }
                    for (i, f) in filled.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("▪ {}", f.label())).size(12.0));
                            if ui.small_button("x").on_hover_text("Remover campo").clicked() {
                                remove = Some((r.name.clone(), i));
                            }
                        });
                    }
                })
                .response
                .on_hover_text(format!("{}\n{}{}", r.description, r.required_types.clone().map(|t| format!("requiredTypes {t}\n")).unwrap_or_default(), if r.no_join { "joinPredicate None (fora da junção)" } else { "" }));
            if resp.interact(Sense::click()).clicked() && self.held.is_some() {
                drop = Some(r.clone());
            }
        }
        if let Some((k, i)) = remove {
            self.remove_field(&k, i);
        }
        if let (Some(r), Some(f)) = (drop, self.held.clone()) {
            self.drop_into(&r, f);
        }
        let counts = self.current().map(|c| c.counts()).unwrap_or_default();
        ui.add_space(4.0);
        let status = if v.conditions.is_empty() {
            "sem conditions declaradas".to_string()
        } else {
            match active_mapping(&v.conditions, &counts) {
                Some((m, a)) => format!("dataViewMapping nº {} (alternativa {}) satisfeito · tipos: {}", m + 1, a + 1, v.mappings.join(", ")),
                None => "nenhuma condição satisfeita".into(),
            }
        };
        ui.label(egui::RichText::new(status).size(11.0).color(Color32::from_rgb(0x2E, 0x6B, 0x3F)));
        ui.label(egui::RichText::new(&self.message).size(11.0));
        ui.separator();
        ui.label(egui::RichText::new("Dados do modelo").strong());
        egui::ScrollArea::vertical().id_salt("field_list").show(ui, |ui| {
            for f in Self::fields(sim) {
                let held = self.held.as_ref() == Some(&f);
                let glyph = if f.measure { "[m]" } else if f.numeric { "Σ" } else { "·" };
                if ui.selectable_label(held, format!("{glyph} {}[{}]", f.table, f.name)).clicked() {
                    self.held = if held { None } else { Some(f.clone()) };
                }
            }
        });
    }

    pub fn format_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Formatar visual").strong().size(14.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::ComboBox::from_id_salt("theme").selected_text(self.theme_name()).width(150.0).show_ui(ui, |ui| {
                    let base = format!("Base {}", self.cat.themes.base.name);
                    ui.selectable_value(&mut self.theme, 0, base);
                    for i in self.theme_order() {
                        let t = &self.cat.themes.built_in[i - 1];
                        let n = t.name.clone().unwrap_or_else(|| t.file.clone());
                        let label = if built_in_rank(&t.file).is_some() { n } else { format!("{n} (fora da lista)") };
                        ui.selectable_value(&mut self.theme, i, label);
                    }
                });
            });
        });
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.theme_path).hint_text("caminho do tema .json").desired_width(170.0));
            if ui.button("Procurar tema").on_hover_text("Como BrowseForTheme: lê o arquivo (.json ou qualquer) e usa name e dataColors").clicked() {
                self.import_theme();
            }
        });
        let Some(c) = self.current().cloned() else {
            ui.separator();
            ui.label(egui::RichText::new("Selecione um visual para ver os cartões de formatação (objects) dele.").size(11.5).color(Color32::from_gray(110)));
            return;
        };
        let v = self.visual().clone();
        ui.label(egui::RichText::new(format!("{} · {} cartões · {} propriedades (objects)", c.name.get(c.name.len().saturating_sub(6)..).unwrap_or(""), v.cards.len(), v.cards.iter().map(|c| c.properties.len()).sum::<usize>())).size(10.5).color(Color32::from_gray(110)));
        ui.separator();
        let palette = self.palette();
        let mut change: Option<(String, String, PropVal)> = None;
        egui::ScrollArea::vertical().id_salt("fmt").show(ui, |ui| {
            for card in &v.cards {
                egui::CollapsingHeader::new(egui::RichText::new(format!("{}  ({})", card.label, card.name)).strong()).id_salt(("card", &c.name, &card.name)).default_open(card.name == "dataPoint" || card.name == "labels").show(ui, |ui| {
                    for p in &card.properties {
                        let cur = c.prop(&card.name, &p.name).cloned();
                        let label = if p.label.is_empty() { p.name.clone() } else { format!("{} ({})", p.label, p.name) };
                        let tip = format!("type {}{}{}", p.ty.clone().unwrap_or_else(|| "?".into()), p.from.clone().map(|f| format!("\nvem de {f}")).unwrap_or_default(), p.condition.clone().map(|c| format!("\nsó aparece se {c}")).unwrap_or_default());
                        ui.horizontal(|ui| match p.kind.as_str() {
                            "bool" => {
                                let def = matches!(p.name.as_str(), "show" | "showAxisTitle" | "titleWrap") && card.name != "labels";
                                let mut b = match cur { Some(PropVal::Bool(b)) => b, _ => def };
                                if ui.checkbox(&mut b, egui::RichText::new(&label).size(11.5)).on_hover_text(&tip).changed() {
                                    change = Some((card.name.clone(), p.name.clone(), PropVal::Bool(b)));
                                }
                            }
                            "numeric" | "integer" => {
                                let mut n = match cur { Some(PropVal::Num(n)) => n, _ => 0.0 };
                                ui.label(egui::RichText::new(&label).size(11.5)).on_hover_text(&tip);
                                let dv = if p.kind == "integer" { egui::DragValue::new(&mut n).speed(1.0).fixed_decimals(0) } else { egui::DragValue::new(&mut n).speed(0.5) };
                                if ui.add(dv).changed() {
                                    change = Some((card.name.clone(), p.name.clone(), PropVal::Num(n)));
                                }
                            }
                            "fill.solid.color" => {
                                let mut col = match cur { Some(PropVal::Color(c)) => c, _ => palette[0] };
                                if ui.color_edit_button_srgba(&mut col).changed() {
                                    change = Some((card.name.clone(), p.name.clone(), PropVal::Color(col)));
                                }
                                ui.label(egui::RichText::new(&label).size(11.5)).on_hover_text(&tip);
                                ui.label(egui::RichText::new("fx").size(10.0).color(Color32::from_gray(130))).on_hover_text("Aceita formatação condicional: escala de cores, regras ou valor do campo");
                            }
                            "text" => {
                                let mut s = match cur { Some(PropVal::Text(s)) => s, _ => String::new() };
                                ui.label(egui::RichText::new(&label).size(11.5)).on_hover_text(&tip);
                                if ui.add(egui::TextEdit::singleline(&mut s).desired_width(120.0)).changed() {
                                    change = Some((card.name.clone(), p.name.clone(), PropVal::Text(s)));
                                }
                            }
                            other => {
                                let ctl = match other {
                                    "enumeration" => "lista",
                                    "fillRule" => "escala de cores",
                                    k if k.starts_with("formatting.") => "Aa formatação",
                                    _ => "·",
                                };
                                ui.label(egui::RichText::new(format!("{label}  [{ctl}]")).size(11.5)).on_hover_text(&tip);
                            }
                        });
                    }
                });
            }
        });
        if let Some((card, prop, val)) = change {
            self.persist(&card, &prop, val);
        }
    }

    /// Loads the current report page into the canvas: the page is the single owner of its visuals.
    /// A visual inserted from the ribbon (`placed == false`) gets its spot here, like
    /// renderScaleForContainer placing a container that isn't positioned yet.
    pub fn sync_in(&mut self, sim: &Sim) {
        let page = sim.page();
        let mut out: Vec<Container> = Vec::with_capacity(page.visuals.len());
        for (i, v) in page.visuals.iter().enumerate() {
            let mut c = v.def.clone().unwrap_or_else(|| self.container_for_kind(&v.kind, i));
            c.pos = Rc { x: (v.x * PAGE_W).round(), y: (v.y * PAGE_H).round(), w: (v.w * PAGE_W).round(), h: (v.h * PAGE_H).round() };
            if !v.placed {
                let others: Vec<Rc> = out.iter().map(|c| c.pos).collect();
                c.pos = new_visual_rect_with(&others, self.stylable_header);
                c.z = out.iter().map(|c| c.z).max().map(|m| m + 1).unwrap_or(0);
            }
            // a pasted copy keeps the original's definition but must have its own name
            if out.iter().any(|o| o.name == c.name) {
                c.name = self.fresh_name();
                c.conversion_source = None;
            }
            out.push(c);
        }
        self.containers = out;
        self.sel = match sim.selection {
            Selection::Visual(i) if i < self.containers.len() => Some(i),
            _ => None,
        };
        self.pulled = self.containers.clone();
        self.pulled_sel = self.sel;
        self.pulled_page = sim.report.current;
        // ribbon inserts that still need a place are written back right away
        if page.visuals.iter().any(|v| !v.placed) {
            self.pulled.clear();
        }
    }

    /// Writes the canvas back to the report page when anything changed (fields, format, type,
    /// position, size, selection, inserts and deletes).
    pub fn sync_out(&mut self, sim: &mut Sim) {
        if sim.report.current != self.pulled_page {
            return; // the page changed in between: the next sync_in loads the new one
        }
        if self.containers == self.pulled && self.sel == self.pulled_sel {
            return;
        }
        let old = sim.page().visuals.clone();
        let visuals: Vec<SimVisual> = self
            .containers
            .iter()
            .map(|c| SimVisual {
                kind: self.def(&c.visual_type).map(|d| d.title.clone()).unwrap_or_else(|| c.visual_type.clone()),
                x: c.pos.x / PAGE_W,
                y: c.pos.y / PAGE_H,
                w: c.pos.w / PAGE_W,
                h: c.pos.h / PAGE_H,
                group: old.iter().find(|o| o.def.as_ref().map(|d| d.name == c.name).unwrap_or(false)).and_then(|o| o.group),
                def: Some(c.clone()),
                placed: true,
            })
            .collect();
        sim.set_page_visuals(visuals);
        if self.sel != self.pulled_sel || self.sel.is_some() || matches!(sim.selection, Selection::Visual(_)) {
            sim.selection = match self.sel {
                Some(i) => Selection::Visual(i),
                None if matches!(sim.selection, Selection::Visual(_)) => Selection::None,
                None => sim.selection,
            };
        }
        self.pulled = self.containers.clone();
        self.pulled_sel = self.sel;
    }

    fn fresh_name(&mut self) -> String {
        self.next_id += 1;
        format!("{:020x}", (self.next_id as u64 + 0x51).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 4)
    }

    /// Visual type for a container the ribbon created by its English name.
    pub fn type_for_kind(kind: &str) -> &'static str {
        let k = kind.to_lowercase();
        match () {
            _ if k.contains("clustered column") => "clusteredColumnChart",
            _ if k.contains("stacked column") => "columnChart",
            _ if k.contains("clustered bar") => "clusteredBarChart",
            _ if k.contains("bar") => "barChart",
            _ if k.contains("line") && !k.starts_with("shape") => "lineChart",
            _ if k.contains("pie") => "pieChart",
            _ if k.contains("donut") => "donutChart",
            _ if k.contains("card") => "card",
            _ if k.contains("matrix") => "pivotTable",
            _ if k.contains("table") => "tableEx",
            _ if k.contains("slicer") && !k.contains("button") => "slicer",
            _ if k.contains("text box") => "textbox",
            _ if k.contains("image") => "image",
            _ if k.contains("q&a") => "qnaVisual",
            _ if k.contains("key influencers") => "keyDriversVisual",
            _ if k.contains("decomposition") => "decompositionTreeVisual",
            _ if k.contains("narrative") => "aiNarratives",
            _ if k.contains("paginated") => "rdlVisual",
            _ if k.contains("button") => "actionButton",
            _ if k.contains("shape") => "basicShape",
            _ if k.contains("map") => "map",
            _ => "",
        }
    }

    fn container_for_kind(&mut self, kind: &str, i: usize) -> Container {
        let ty = Self::type_for_kind(kind);
        Container {
            name: self.fresh_name(),
            visual_type: if ty.is_empty() { kind.to_string() } else { ty.to_string() },
            pos: DEFAULT_VISUAL_POSITION,
            z: i as i32,
            tab_order: i as i32,
            wells: HashMap::new(),
            objects: BTreeMap::new(),
            conversion_source: None,
            auto_select: false,
        }
    }

    /// Toolbar + page of the Visuals view.
    pub fn canvas(&mut self, ui: &mut egui::Ui, sim: &Sim) {
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            if ui.button("Novo visual").on_hover_text("Inserir > Novo visual: insertVisual -> bYR -> addEmptyVisualContainer (colunas empilhadas)").clicked() {
                self.insert_visual(None);
            }
            if ui.add_enabled(self.sel.is_some(), egui::Button::new("Excluir")).clicked() {
                self.delete_selected();
            }
            ui.separator();
            if ui.button("Salvar definição").on_hover_text("serializeVisualContainerConfig: name, layouts, singleVisual{visualType, projections, prototypeQuery, objects}").clicked() {
                self.save_report();
            }
            if ui.button("Restaurar").clicked() {
                self.open_report(sim);
            }
            ui.checkbox(&mut self.stylable_header, "Cabeçalho estilizável").on_hover_text("getAutoLayoutVisualVCHeader: ligado = 0, desligado = 20 px somados ao y do visual novo");
            ui.checkbox(&mut self.snap_to_grid, "Ajustar à grade").on_hover_text("DotGridLayoutStrategyService: grade de 96/12 = 8 px; setas andam 8 px (Shift: 96 px)");
        });
        let keys = if self.snap_to_grid { "setas movem 8 px (Shift: 96 px)" } else { "setas movem 1 px (Shift: 10 px)" };
        ui.label(egui::RichText::new(format!("Página \"{}\" · {} visual(is) · arraste para mover, puxe um canto para redimensionar, {keys}, Ctrl+Shift+setas mudam o tamanho", sim.page().name, self.containers.len())).size(11.0).color(Color32::from_gray(110)));
        let full = ui.available_rect_before_wrap();
        let p = ui.painter().clone();
        p.rect_filled(full, 0.0, Color32::from_rgb(0xE9, 0xEA, 0xEC));
        let log_h = 18.0 * self.log.len().min(4) as f32 + 6.0;
        let area = Rect::from_min_max(full.min + Vec2::splat(14.0), full.max - Vec2::new(14.0, 14.0 + log_h));
        let k = (area.width() / PAGE_W).min(area.height() / PAGE_H);
        let page = Rect::from_min_size(area.min, Vec2::new(PAGE_W * k, PAGE_H * k));
        p.rect_filled(page, 2.0, Color32::WHITE);
        p.rect_stroke(page, 2.0, Stroke::new(1.0_f32, Color32::from_gray(210)), StrokeKind::Inside);
        self.page_area(ui, page, true);
        if self.containers.is_empty() {
            p.text(page.center(), Align2::CENTER_CENTER, "Página vazia: use \"Novo visual\" ou escolha um tipo na lista", FontId::proportional(14.0), Color32::from_gray(140));
        }
        for (n, l) in self.log.iter().rev().take(4).enumerate() {
            let l: String = l.chars().take(((full.width() - 40.0) / 7.6) as usize).collect();
            p.text(Pos2::new(full.left() + 16.0, full.bottom() - 10.0 - n as f32 * 18.0), Align2::LEFT_BOTTOM, l, FontId::monospace(11.0), Color32::from_gray(90));
        }
        let _ = ui.allocate_rect(full, Sense::hover());
    }

    /// Draws every container of the page inside `page` (screen rect) and handles select, move,
    /// resize, arrow-key nudge and Delete. Used by both the Visuals view and the report page.
    pub fn page_area(&mut self, ui: &mut egui::Ui, page: Rect, deselect_on_background: bool) {
        let kx = page.width() / PAGE_W;
        let ky = page.height() / PAGE_H;
        let to_screen = |r: &Rc| Rect::from_min_size(page.min + Vec2::new(r.x * kx, r.y * ky), Vec2::new(r.w * kx, r.h * ky));
        let resp = ui.interact(page.expand(6.0), ui.id().with("report_page_area"), Sense::click_and_drag());
        let mut order: Vec<usize> = (0..self.containers.len()).collect();
        order.sort_by_key(|&i| self.containers[i].z);
        let handle_at = |r: Rect, pt: Pos2| -> Option<u8> {
            [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()].iter().position(|c| (*c - pt).length() <= 8.0).map(|i| i as u8)
        };
        // cursor feedback
        if let Some(h) = resp.hover_pos() {
            let over_handle = self.sel.and_then(|i| self.containers.get(i)).and_then(|c| handle_at(to_screen(&c.pos), h));
            match over_handle {
                Some(0) | Some(3) => ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe),
                Some(_) => ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNeSw),
                None if order.iter().any(|&i| to_screen(&self.containers[i].pos).contains(h)) => ui.ctx().set_cursor_icon(egui::CursorIcon::Grab),
                None => {}
            }
        }
        if resp.drag_started() || resp.clicked() {
            if let Some(pt) = resp.interact_pointer_pos().map(|pt| if resp.drag_started() { ui.input(|i| i.pointer.press_origin()).unwrap_or(pt) } else { pt }) {
                let on_handle = self.sel.and_then(|i| self.containers.get(i).and_then(|c| handle_at(to_screen(&c.pos), pt)).map(|h| (i, h)));
                if let (Some((i, corner)), true) = (on_handle, resp.drag_started()) {
                    self.drag = Some(Drag::Resize { i, corner, start: self.containers[i].pos, from: pt });
                } else {
                    let hit = order.iter().rev().copied().find(|&i| to_screen(&self.containers[i].pos).contains(pt));
                    if hit.is_some() || deselect_on_background || page.contains(pt) {
                        self.select(hit);
                    }
                    if resp.drag_started() {
                        self.drag = hit.map(|i| Drag::Move { i, start: self.containers[i].pos, from: pt });
                    }
                }
            }
        }
        if resp.dragged() {
            if let (Some(d), Some(pt)) = (self.drag, resp.interact_pointer_pos()) {
                match d {
                    Drag::Move { i, start, from } => {
                        let c = &mut self.containers[i];
                        c.pos.x = (start.x + (pt.x - from.x) / kx).clamp(0.0, PAGE_W - c.pos.w).round();
                        c.pos.y = (start.y + (pt.y - from.y) / ky).clamp(0.0, PAGE_H - c.pos.h).round();
                        if self.snap_to_grid {
                            c.pos = snap_rect(c.pos);
                        }
                    }
                    Drag::Resize { i, corner, start, from } => {
                        let (dx, dy) = ((pt.x - from.x) / kx, (pt.y - from.y) / ky);
                        let (mut x0, mut y0, mut x1, mut y1) = (start.x, start.y, start.x + start.w, start.y + start.h);
                        if corner == 0 || corner == 2 { x0 = (x0 + dx).clamp(0.0, x1 - MIN_VISUAL_SIZE); } else { x1 = (x1 + dx).clamp(x0 + MIN_VISUAL_SIZE, PAGE_W); }
                        if corner == 0 || corner == 1 { y0 = (y0 + dy).clamp(0.0, y1 - MIN_VISUAL_SIZE); } else { y1 = (y1 + dy).clamp(y0 + MIN_VISUAL_SIZE, PAGE_H); }
                        let r = Rc { x: x0.round(), y: y0.round(), w: (x1 - x0).round(), h: (y1 - y0).round() };
                        self.containers[i].pos = if self.snap_to_grid { snap_rect(r) } else { r };
                    }
                }
            }
        }
        if resp.drag_stopped() {
            match self.drag.take() {
                Some(Drag::Move { i, .. }) => {
                    let p = self.containers[i].pos;
                    self.message = format!("Visual movido para x={:.0} y={:.0}.", p.x, p.y);
                    self.trace(format!("moveCanvasItem -> layouts[0].position x={:.0} y={:.0}", p.x, p.y));
                }
                Some(Drag::Resize { i, .. }) => {
                    let p = self.containers[i].pos;
                    self.message = format!("Visual redimensionado para {:.0}×{:.0}.", p.w, p.h);
                    self.trace(format!("resize -> layouts[0].position {:.0}x{:.0}", p.w, p.h));
                }
                None => {}
            }
        }
        // keyboard: arrows nudge the selected visual, Delete removes it (only when no text box has focus)
        if let Some(i) = self.sel {
            if ui.ctx().memory(|m| m.focused().is_none()) && i < self.containers.len() {
                let (l, r, u, d, shift, ctrl, del) = ui.input(|inp| (inp.key_pressed(egui::Key::ArrowLeft), inp.key_pressed(egui::Key::ArrowRight), inp.key_pressed(egui::Key::ArrowUp), inp.key_pressed(egui::Key::ArrowDown), inp.modifiers.shift, inp.modifiers.command, inp.key_pressed(egui::Key::Delete)));
                let snap = self.snap_to_grid;
                let c = &mut self.containers[i];
                for (pressed, dir) in [(l, Nudge::Left), (r, Nudge::Right), (u, Nudge::Up), (d, Nudge::Down)] {
                    if pressed {
                        c.pos = key_transform(c.pos, dir, shift, ctrl, snap);
                    }
                }
                if del {
                    self.delete_selected();
                }
            }
        }
        let p = ui.painter().with_clip_rect(page.expand(8.0));
        let palette = self.palette();
        let fg = hex(&self.cat.themes.base.foreground);
        let k = kx.min(ky);
        for &i in &order {
            let Some(c) = self.containers.get(i) else { continue };
            let r = to_screen(&c.pos);
            match self.def(&c.visual_type) {
                Some(d) => draw_visual(&p, r, c, d, &palette, fg, (k * 1.6).clamp(0.55, 1.0)),
                None => {
                    p.rect_filled(r, 3.0, Color32::from_rgb(0xFB, 0xFB, 0xFC));
                    p.rect_stroke(r, 3.0, Stroke::new(1.0_f32, Color32::from_gray(222)), StrokeKind::Inside);
                    p.text(r.left_top() + Vec2::new(6.0, 5.0), Align2::LEFT_TOP, &c.visual_type, FontId::proportional(11.0), Color32::from_gray(110));
                }
            }
            if Some(i) == self.sel {
                p.rect_stroke(r.expand(2.0), 2.0, Stroke::new(1.5_f32, Color32::from_rgb(0x11, 0x8D, 0xFF)), StrokeKind::Outside);
                for corner in [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()] {
                    p.rect_filled(Rect::from_center_size(corner, Vec2::splat(8.0)), 1.0, Color32::WHITE);
                    p.rect_stroke(Rect::from_center_size(corner, Vec2::splat(8.0)), 1.0, Stroke::new(1.0_f32, Color32::from_gray(90)), StrokeKind::Inside);
                }
            }
        }
    }
}

/// Smallest width/height while resizing: TransformElement default options minWidth/minHeight 15
/// (desktop.min.js 69267-69276; maxWidth/maxHeight 1e4).
pub const MIN_VISUAL_SIZE: f32 = 15.0;
/// Dot grid unit: module 625970 `vI = {UnitLength: 96, UnitDivisions: 12}` (desktop.min.js 307139).
pub const GRID_UNIT_LENGTH: f32 = 96.0;
pub const GRID_UNIT_DIVISIONS: f32 = 12.0;
/// Arrow-key steps without snap: TransformElement.attachKeyHandlers `l = shift ? 10 : 1` (69292).
pub const NUDGE_SMALL: f32 = 1.0;
pub const NUDGE_BIG: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nudge { Up, Down, Left, Right }

/// DotGridLayoutStrategyService.applyNudge (desktop.min.js 263084): step = big ? UnitLength :
/// UnitLength / divisions; floor (backwards) or ceil (forwards) to the step, and if already on
/// it, move one more step.
pub fn apply_nudge(v: f32, divisions: f32, backwards: bool, big: bool) -> f32 {
    let v = v.round();
    let step = if big { GRID_UNIT_LENGTH } else { GRID_UNIT_LENGTH / divisions };
    let mut r = step * if backwards { (v / step).floor() } else { (v / step).ceil() };
    if r == v {
        r += if backwards { -step } else { step };
    }
    r
}

/// getNearestUnscaledGridRect (263106): both corners round to the nearest grid point
/// (getNearestUnscaledGridCoordinate: round(t / (96/12)) * 8), then limitAdjustment shifts the
/// rect back inside the page.
pub fn snap_rect(r: Rc) -> Rc {
    let g = GRID_UNIT_LENGTH / GRID_UNIT_DIVISIONS;
    let s = |v: f32| (v / g).round() * g;
    let (mut x0, mut y0, mut x1, mut y1) = (s(r.x), s(r.y), s(r.x + r.w), s(r.y + r.h));
    if x1 - x0 < g { x1 = x0 + g; }
    if y1 - y0 < g { y1 = y0 + g; }
    let adj = |a: f32, b: f32, lo: f32, len: f32| if a < lo { lo - a } else if b > lo + len { lo + len - b } else { 0.0 };
    let dx = adj(x0, x1, 0.0, PAGE_W);
    let dy = adj(y0, y1, 0.0, PAGE_H);
    x0 += dx; x1 += dx; y0 += dy; y1 += dy;
    Rc { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
}

/// One arrow key on the selected visual (TransformElement.attachKeyHandlers, 69288-69349):
/// Ctrl+Shift+arrow resizes by 1 px (down/left shrink, up/right grow) keeping it centred: the
/// origin moves 1 px when the new length is even (shrink) or odd (grow). Otherwise arrows move
/// 1 px (Shift: 10), or with snap to grid apply_nudge (8 px, Shift: 96). The result is held
/// inside the page (restrictTo) and to MIN_VISUAL_SIZE.
pub fn key_transform(mut r: Rc, dir: Nudge, shift: bool, ctrl: bool, snap: bool) -> Rc {
    let even = |v: f32| (v / 2.0) == (v / 2.0).round();
    if shift && ctrl {
        match dir {
            Nudge::Down => { if r.h - 1.0 >= MIN_VISUAL_SIZE { r.h -= 1.0; if even(r.h) { r.y += 1.0; } } }
            Nudge::Up => { r.h += 1.0; if !even(r.h) { r.y -= 1.0; } }
            Nudge::Left => { if r.w - 1.0 >= MIN_VISUAL_SIZE { r.w -= 1.0; if even(r.w) { r.x += 1.0; } } }
            Nudge::Right => { r.w += 1.0; if !even(r.w) { r.x -= 1.0; } }
        }
    } else if ctrl {
        return r;
    } else if snap {
        match dir {
            Nudge::Left => r.x = apply_nudge(r.x, GRID_UNIT_DIVISIONS, true, shift),
            Nudge::Right => r.x = apply_nudge(r.x, GRID_UNIT_DIVISIONS, false, shift),
            Nudge::Up => r.y = apply_nudge(r.y, GRID_UNIT_DIVISIONS, true, shift),
            Nudge::Down => r.y = apply_nudge(r.y, GRID_UNIT_DIVISIONS, false, shift),
        }
    } else {
        let step = if shift { NUDGE_BIG } else { NUDGE_SMALL };
        match dir {
            Nudge::Left => r.x -= step,
            Nudge::Right => r.x += step,
            Nudge::Up => r.y -= step,
            Nudge::Down => r.y += step,
        }
    }
    // restrictTo(dimensions, parent): size first, then origin
    r.w = r.w.min(PAGE_W);
    r.h = r.h.min(PAGE_H);
    r.x = r.x.min(PAGE_W - r.w).max(0.0);
    r.y = r.y.min(PAGE_H - r.h).max(0.0);
    r
}

#[derive(Clone, Copy, Debug)]
enum Drag {
    Move { i: usize, start: Rc, from: Pos2 },
    Resize { i: usize, corner: u8, start: Rc, from: Pos2 },
}

/// Draws one container from its own projections, objects and the theme palette.
pub fn draw_visual(p: &egui::Painter, card: Rect, c: &Container, v: &VisualDef, palette: &[Color32], fg: Color32, k: f32) {
    p.rect_filled(card, 3.0, Color32::WHITE);
    p.rect_stroke(card, 3.0, Stroke::new(1.0, Color32::from_gray(225)), StrokeKind::Inside);
    let fs = |s: f32| FontId::proportional((s * k).max(7.0));
    let wells = |r: &Role| c.wells.get(&r.name).cloned().unwrap_or_default();
    let groups: Vec<Field> = v.roles.iter().filter(|r| r.kind != "Measure").flat_map(|r| wells(r)).collect();
    let measures: Vec<Field> = v.roles.iter().filter(|r| r.kind == "Measure" && r.name != "Tooltips").flat_map(|r| wells(r)).collect();
    let series_role = v.roles.iter().find(|r| r.name == "Series");
    let has_series = series_role.map(|r| !wells(r).is_empty()).unwrap_or(false);
    let series_n = if has_series { 3 } else { 1 }.max(measures.len().max(1));
    let title = if measures.is_empty() && groups.is_empty() {
        v.title.clone()
    } else {
        let m: Vec<String> = measures.iter().map(|f| f.label()).collect();
        let g: Vec<String> = groups.iter().map(|f| f.name.clone()).collect();
        format!("{} por {}", m.join(" e "), g.join(" e "))
    };
    let title = match c.prop("title", "text") {
        Some(PropVal::Text(t)) if !t.is_empty() => t.clone(),
        _ => title,
    };
    if c.bool_prop("title", "show", true) {
        p.text(card.left_top() + Vec2::new(8.0, 6.0), Align2::LEFT_TOP, &title, fs(13.0), fg);
    }
    let legend_row = if has_series && c.bool_prop("legend", "show", true) { 14.0 * k + 4.0 } else { 0.0 };
    let body = Rect::from_min_max(card.min + Vec2::new(26.0 * k + 6.0, 30.0 * k + 8.0 + legend_row), card.max - Vec2::new(10.0, 22.0 * k + 4.0));
    let custom = match c.prop("dataPoint", "defaultColor").or(c.prop("dataPoint", "fill")) {
        Some(PropVal::Color(c)) => Some(*c),
        _ => None,
    };
    let color = |i: usize| if i == 0 { custom.unwrap_or(palette[0]) } else { palette[i % palette.len()] };
    let labels = c.bool_prop("labels", "show", false);
    let cats = ["Norte", "Sul", "Leste", "Oeste", "Centro", "Ilhas"];
    let val = |c: usize, s: usize| 0.25 + 0.7 * (((c * 37 + s * 23 + 11) % 17) as f32 / 17.0);
    if v.roles.is_empty() || (measures.is_empty() && groups.is_empty()) {
        // empty visual: the type's icon area with the bucket hint, as on the real canvas
        p.rect_filled(body.shrink(6.0), 3.0, palette[0].gamma_multiply(0.06));
        p.text(body.center(), Align2::CENTER_CENTER, if v.roles.is_empty() { v.title.clone() } else { "Adicione campos".to_string() }, fs(12.0), Color32::from_gray(140));
        return;
    }
    let id = v.id.as_str();
    let horizontal = id.contains("BarChart") || id == "barChart";
    if id.contains("Column") || id.contains("Bar") || id == "columnChart" || id == "barChart" || id == "ribbonChart" || id == "waterfallChart" {
        let n = cats.len();
        let stacked = id.contains("hundred") || id == "columnChart" || id == "barChart" || id == "ribbonChart";
        if c.bool_prop("valueAxis", "show", true) {
            p.line_segment([body.left_bottom(), body.left_top()], Stroke::new(1.0, Color32::from_gray(200)));
        }
        for ci in 0..n {
            let slot = if horizontal { body.height() / n as f32 } else { body.width() / n as f32 };
            let mut acc = 0.0;
            for s in 0..series_n {
                let h = val(ci, s) / if stacked { series_n as f32 } else { 1.0 };
                let r = if horizontal {
                    let y = body.top() + ci as f32 * slot + slot * 0.15;
                    let th = if stacked { slot * 0.7 } else { slot * 0.7 / series_n as f32 };
                    let y = if stacked { y } else { y + s as f32 * th };
                    let x0 = body.left() + if stacked { acc * body.width() } else { 0.0 };
                    Rect::from_min_size(Pos2::new(x0, y), Vec2::new(h * body.width(), th))
                } else {
                    let tw = if stacked { slot * 0.6 } else { slot * 0.7 / series_n as f32 };
                    let x = body.left() + ci as f32 * slot + slot * 0.15 + if stacked { 0.0 } else { s as f32 * tw };
                    let y1 = body.bottom() - if stacked { acc * body.height() } else { 0.0 };
                    Rect::from_min_max(Pos2::new(x, y1 - h * body.height()), Pos2::new(x + tw, y1))
                };
                p.rect_filled(r, 1.0, color(s));
                if labels {
                    p.text(if horizontal { r.right_center() + Vec2::new(3.0, 0.0) } else { r.center_top() - Vec2::new(0.0, 2.0) }, if horizontal { Align2::LEFT_CENTER } else { Align2::CENTER_BOTTOM }, format!("{:.0}", h * 1000.0), fs(9.0), fg);
                }
                acc += h;
            }
            if c.bool_prop("categoryAxis", "show", true) {
                let pos = if horizontal { Pos2::new(body.left() - 3.0, body.top() + (ci as f32 + 0.5) * slot) } else { Pos2::new(body.left() + (ci as f32 + 0.5) * slot, body.bottom() + 3.0) };
                p.text(pos, if horizontal { Align2::RIGHT_CENTER } else { Align2::CENTER_TOP }, cats[ci], fs(9.5), fg);
            }
        }
    } else if id.contains("line") || id.contains("Area") || id == "areaChart" {
        let n = cats.len();
        for s in 0..series_n {
            let pts: Vec<Pos2> = (0..n).map(|ci| Pos2::new(body.left() + ci as f32 / (n - 1) as f32 * body.width(), body.bottom() - val(ci, s) * body.height())).collect();
            if id.contains("rea") {
                let mut poly = pts.clone();
                poly.push(body.right_bottom());
                poly.push(body.left_bottom());
                p.add(egui::Shape::convex_polygon(poly, color(s).gamma_multiply(0.25), Stroke::NONE));
            }
            p.add(egui::Shape::line(pts.clone(), Stroke::new(2.5, color(s))));
            if labels {
                for (ci, pt) in pts.iter().enumerate() {
                    p.text(*pt - Vec2::new(0.0, 5.0), Align2::CENTER_BOTTOM, format!("{:.0}", val(ci, s) * 1000.0), fs(9.0), fg);
                }
            }
        }
    } else if id == "pieChart" || id == "donutChart" || id == "funnel" || id == "treemap" {
        let ctr = body.center();
        let rad = body.width().min(body.height()) * 0.45;
        let total: f32 = (0..cats.len()).map(|i| val(i, 0)).sum();
        let mut a0 = -std::f32::consts::FRAC_PI_2;
        for i in 0..cats.len() {
            let a1 = a0 + val(i, 0) / total * std::f32::consts::TAU;
            let steps = 24;
            let mut poly = vec![ctr];
            for s in 0..=steps {
                let a = a0 + (a1 - a0) * s as f32 / steps as f32;
                poly.push(ctr + Vec2::new(a.cos(), a.sin()) * rad);
            }
            p.add(egui::Shape::convex_polygon(poly, color(i), Stroke::new(1.0, Color32::WHITE)));
            a0 = a1;
        }
        if id == "donutChart" {
            p.circle_filled(ctr, rad * 0.55, Color32::WHITE);
        }
    } else if id.contains("ard") || id == "kpi" || id == "gauge" {
        p.text(body.center(), Align2::CENTER_CENTER, "1,24 mi", fs(34.0), custom.unwrap_or(fg));
        p.text(body.center() + Vec2::new(0.0, 26.0 * k), Align2::CENTER_TOP, measures.first().map(|f| f.label()).unwrap_or_default(), fs(11.0), Color32::from_gray(120));
    } else if id.contains("able") || id.contains("atrix") {
        let cols: Vec<String> = groups.iter().chain(measures.iter()).map(|f| f.label()).collect();
        let cw = body.width() / cols.len().max(1) as f32;
        let rh = 18.0 * k;
        p.rect_filled(Rect::from_min_size(body.min, Vec2::new(body.width(), rh)), 0.0, palette[0].gamma_multiply(0.2));
        for (i, col) in cols.iter().enumerate() {
            p.text(body.min + Vec2::new(i as f32 * cw + 4.0, 3.0), Align2::LEFT_TOP, col, fs(10.0), fg);
        }
        for r in 0..cats.len() {
            let y = body.top() + rh + r as f32 * rh;
            if y + rh > body.bottom() {
                break;
            }
            p.line_segment([Pos2::new(body.left(), y + rh - 1.0), Pos2::new(body.right(), y + rh - 1.0)], Stroke::new(0.5, Color32::from_gray(225)));
            for (i, _) in cols.iter().enumerate() {
                let t = if i < groups.len() { cats[r].to_string() } else { format!("{:.0}", val(r, i) * 1000.0) };
                p.text(Pos2::new(body.left() + i as f32 * cw + 4.0, y + 2.0), Align2::LEFT_TOP, t, fs(10.0), fg);
            }
        }
    } else {
        p.rect_filled(body.shrink(6.0), 3.0, palette[0].gamma_multiply(0.12));
        p.text(body.center(), Align2::CENTER_CENTER, format!("{} · {}", v.title, v.mappings.join(", ")), fs(11.0), fg);
    }
    if has_series && c.bool_prop("legend", "show", true) {
        for s in 0..series_n {
            let at = Pos2::new(card.left() + 12.0 + s as f32 * 52.0 * k, card.top() + 8.0 + 20.0 * k + 6.0);
            p.circle_filled(at, 3.0, color(s));
            p.text(at + Vec2::new(5.0, 0.0), Align2::LEFT_CENTER, format!("Série {}", s + 1), fs(9.0), fg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cat() -> Catalog {
        load()
    }

    #[test]
    fn catalog_has_column_chart_roles() {
        let c = cat();
        let v = c.visuals.iter().find(|v| v.id == "clusteredColumnChart").unwrap();
        let names: Vec<&str> = v.roles.iter().map(|r| r.name.as_str()).collect();
        for n in ["Category", "Series", "Y", "Tooltips"] {
            assert!(names.contains(&n), "{n} missing: {names:?}");
        }
    }

    #[test]
    fn legend_takes_one_field_and_then_one_measure() {
        let c = cat();
        let v = c.visuals.iter().find(|v| v.id == "clusteredColumnChart").unwrap();
        assert_eq!(role_max(&v.conditions, "Series"), Some(1));
        let mut counts = HashMap::new();
        counts.insert("Category".to_string(), 1);
        counts.insert("Series".to_string(), 1);
        counts.insert("Y".to_string(), 2);
        assert!(active_mapping(&v.conditions, &counts).is_none(), "legend + 2 measures must not map");
        counts.insert("Y".to_string(), 1);
        assert!(active_mapping(&v.conditions, &counts).is_some());
    }

    #[test]
    fn grouping_bucket_refuses_measures() {
        let c = cat();
        let v = c.visuals.iter().find(|v| v.id == "clusteredColumnChart").unwrap();
        let axis = v.roles.iter().find(|r| r.name == "Category").unwrap();
        let m = Field { table: "Sales".into(), name: "Total".into(), numeric: true, measure: true };
        assert!(accepts(axis, &m).is_err());
        let y = v.roles.iter().find(|r| r.name == "Y").unwrap();
        let txt = Field { table: "Sales".into(), name: "Region".into(), numeric: false, measure: false };
        assert!(accepts(y, &txt).is_err());
    }

    #[test]
    fn built_in_theme_order_follows_constant() {
        assert_eq!(built_in_rank("Bloom.json"), Some(0));
        assert_eq!(built_in_rank("NewExecutive.json"), Some(9));
        assert_eq!(built_in_rank("CopilotDefault.json"), None);
        let t = import_theme_text("{\"name\":\"Meu\",\"dataColors\":[\"#112233\"]}", "meu.json").unwrap();
        assert_eq!(t.data_colors, vec!["#112233".to_string()]);
        assert!(import_theme_text("not json", "x.json").is_none());
    }

    #[test]
    fn new_visual_uses_default_position_then_free_space() {
        assert_eq!(new_visual_rect(&[]), DEFAULT_VISUAL_POSITION);
        let first = DEFAULT_VISUAL_POSITION;
        let second = new_visual_rect(&[first]);
        assert!(intersect(&first, &second).map(|i| i.w * i.h < 1.0).unwrap_or(true), "overlaps: {second:?}");
        assert!(second.w <= NEW_VISUAL_MAX_W && second.h <= NEW_VISUAL_MAX_H);
    }

    #[test]
    fn insert_selects_a_stacked_column_chart_and_state_stays_per_visual() {
        let mut lab = VisualLab::new();
        let a = lab.insert_visual(None);
        assert_eq!(lab.containers[a].visual_type, "columnChart");
        assert_eq!(lab.sel, Some(a));
        let y = lab.visual().roles.iter().find(|r| r.name == "Y").cloned().unwrap();
        lab.drop_into(&y, Field { table: "Sales".into(), name: "Amount".into(), numeric: true, measure: false });
        let b = lab.insert_visual(None);
        assert_eq!(lab.sel, Some(b));
        assert!(lab.containers[b].wells.is_empty());
        assert!(lab.containers[b].z > lab.containers[a].z);
        lab.select(Some(a));
        assert_eq!(lab.current().unwrap().wells["Y"].len(), 1);
    }

    #[test]
    fn convert_moves_fields_and_round_trip_restores_them() {
        let mut lab = VisualLab::new();
        lab.insert_visual(None);
        let roles = lab.visual().roles.clone();
        let r = |n: &str| roles.iter().find(|r| r.name == n).cloned().unwrap();
        lab.drop_into(&r("Category"), Field { table: "Sales".into(), name: "Region".into(), numeric: false, measure: false });
        lab.drop_into(&r("Series"), Field { table: "Products".into(), name: "Category".into(), numeric: false, measure: false });
        lab.drop_into(&r("Y"), Field { table: "Sales".into(), name: "Amount".into(), numeric: true, measure: false });
        let before = lab.current().unwrap().wells.clone();
        let idx = |lab: &VisualLab, id: &str| lab.cat.visuals.iter().position(|v| v.id == id).unwrap();
        let pie = idx(&lab, "pieChart");
        lab.pick_visual_type(pie);
        assert_eq!(lab.current().unwrap().visual_type, "pieChart");
        assert!(!lab.current().unwrap().wells.is_empty());
        let col = idx(&lab, "columnChart");
        lab.pick_visual_type(col);
        assert_eq!(lab.current().unwrap().wells, before, "conversionSourceContext gives the original fields back");
    }

    #[test]
    fn saved_definition_round_trips() {
        let mut lab = VisualLab::new();
        lab.insert_visual(None);
        let y = lab.visual().roles.iter().find(|r| r.name == "Y").cloned().unwrap();
        let f = Field { table: "Sales".into(), name: "Amount".into(), numeric: true, measure: false };
        lab.drop_into(&y, f.clone());
        lab.persist("labels", "show", PropVal::Bool(true));
        let json = lab.report_json();
        let sv = &json["sections"][0]["visualContainers"][0]["config"]["singleVisual"];
        assert_eq!(sv["visualType"], "columnChart");
        assert_eq!(sv["projections"]["Y"][0]["queryRef"], "Sum(Sales.Amount)");
        let text = json.to_string();
        let mut other = VisualLab::new();
        assert_eq!(other.load_report_text(&text, &[f]).unwrap(), 1);
        let c = &other.containers[0];
        assert_eq!(c.wells["Y"][0].name, "Amount");
        assert!(c.bool_prop("labels", "show", false));
        assert_eq!(c.pos, lab.containers[0].pos);
    }

    #[test]
    fn header_offset_follows_get_auto_layout_visual_vc_header() {
        assert_eq!(vc_header_offset(false), 20.0);
        assert_eq!(vc_header_offset(true), 0.0);
        let a = new_visual_rect_with(&[DEFAULT_VISUAL_POSITION], false);
        let b = new_visual_rect_with(&[DEFAULT_VISUAL_POSITION], true);
        assert!(a.y >= b.y);
    }

    #[test]
    fn keyboard_and_grid_follow_transform_element_and_dot_grid() {
        let r = Rc { x: 100.0, y: 100.0, w: 300.0, h: 300.0 };
        // plain arrows: 1 px, Shift 10 px; held inside the page
        assert_eq!(key_transform(r, Nudge::Right, false, false, false).x, 101.0);
        assert_eq!(key_transform(r, Nudge::Up, true, false, false).y, 90.0);
        assert_eq!(key_transform(Rc { x: 3.0, ..r }, Nudge::Left, true, false, false).x, 0.0);
        // Ctrl alone does nothing
        assert_eq!(key_transform(r, Nudge::Right, false, true, false), r);
        // Ctrl+Shift resizes by 1 keeping it centred
        let g = key_transform(r, Nudge::Right, true, true, false);
        assert_eq!((g.x, g.w), (99.0, 301.0));
        let s = key_transform(g, Nudge::Left, true, true, false);
        assert_eq!((s.x, s.w), (100.0, 300.0));
        // snap: 96/12 = 8 px, Shift 96 px; on a grid point it moves a whole step
        assert_eq!(apply_nudge(100.0, 12.0, false, false), 104.0);
        assert_eq!(apply_nudge(104.0, 12.0, false, false), 112.0);
        assert_eq!(apply_nudge(100.0, 12.0, true, false), 96.0);
        assert_eq!(apply_nudge(100.0, 12.0, false, true), 192.0);
        assert_eq!(snap_rect(Rc { x: 13.0, y: 3.0, w: 101.0, h: 50.0 }), Rc { x: 16.0, y: 0.0, w: 96.0, h: 56.0 });
        assert_eq!(MIN_VISUAL_SIZE, 15.0);
    }

    #[test]
    fn edits_go_to_the_report_page_and_ribbon_inserts_get_placed() {
        let mut sim = Sim::new();
        let mut lab = VisualLab::new();
        lab.sync_in(&sim);
        let n = sim.page().visuals.len();
        assert_eq!(lab.containers.len(), n);
        // move + resize + a field on the first visual
        lab.select(Some(0));
        lab.containers[0].pos = Rc { x: 500.0, y: 300.0, w: 400.0, h: 250.0 };
        let y = lab.visual().roles.iter().find(|r| r.name == "Y").cloned().unwrap();
        lab.drop_into(&y, Field { table: "Sales".into(), name: "Amount".into(), numeric: true, measure: false });
        lab.sync_out(&mut sim);
        let v = &sim.page().visuals[0];
        assert!((v.x - 500.0 / PAGE_W).abs() < 1e-4 && (v.w - 400.0 / PAGE_W).abs() < 1e-4);
        assert_eq!(v.def.as_ref().unwrap().wells["Y"].len(), 1);
        assert_eq!(sim.selection, Selection::Visual(0));
        // reading the page again gives the same visual back (as the other view does)
        let mut other = VisualLab::new();
        other.sync_in(&sim);
        assert_eq!(other.containers[0].pos, Rc { x: 500.0, y: 300.0, w: 400.0, h: 250.0 });
        // ribbon Insert > New visual: placed in free space, not on top of the others
        sim.execute("insertVisual", "New visual", "Report");
        other.sync_in(&sim);
        other.sync_out(&mut sim);
        let last = sim.page().visuals.last().unwrap();
        assert!(last.placed);
        assert_eq!(last.def.as_ref().unwrap().visual_type, "columnChart");
    }

    #[test]
    fn base_theme_first_color() {
        assert_eq!(cat().themes.base.data_colors[0], "#118DFF");
    }
}
