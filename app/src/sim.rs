//! A small in-memory model + report that the ribbon commands act on.
//! Rules come from MECHANICS.md (names, limits, enable conditions).

use std::collections::VecDeque;

/// Highest number of recent sources kept (DataImportRibbonFactory.maxHistoryEntries).
pub const MAX_RECENT_SOURCES: usize = 15;
/// Debounce before queued model edits are sent (ModelingRibbonActorBase.modelChangeDebounceTime).
pub const MODEL_CHANGE_DEBOUNCE_MS: u64 = 300;
/// Longest object name (QN.MaximumNameLength).
pub const MAX_NAME_LENGTH: usize = 512;
/// Recent source title / tooltip truncation (HistoryItemHandler.truncate).
pub const RECENT_TITLE_MAX: usize = 100;
pub const RECENT_TOOLTIP_MAX: usize = 512;

#[derive(Clone, Debug)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
    pub measures: Vec<Measure>,
    pub calculated: bool,
    pub date_table: bool,
    pub from_query: bool,
}

#[derive(Clone, Debug)]
pub struct Column {
    pub name: String,
    pub data_type: String,
    pub format: String,
    pub summarize: String,
    pub category: String,
    pub sort_by: Option<String>,
    pub calculated: bool,
}

#[derive(Clone, Debug)]
pub struct Measure {
    pub name: String,
    pub data_type: String,
    pub format: String,
}

#[derive(Clone, Debug)]
pub struct Visual {
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub group: Option<u32>,
    /// The visual's own definition (config.singleVisual: type, fields, format). None until the
    /// report canvas first loads it.
    pub def: Option<crate::visuals::Container>,
    /// false right after Insert: the canvas places it in free space (renderScaleForContainer: !isPositioned).
    pub placed: bool,
}

#[derive(Clone, Debug)]
pub struct Page {
    pub name: String,
    pub visuals: Vec<Visual>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Selection {
    None,
    Table(usize),
    Column(usize, usize),
    Measure(usize, usize),
    Visual(usize),
}

#[derive(Clone, Debug)]
pub struct Report {
    pub pages: Vec<Page>,
    pub current: usize,
    pub theme: usize,
}

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub command: String,
    pub engine: String,
    pub result: String,
}

pub struct Sim {
    pub tables: Vec<Table>,
    pub queries: Vec<String>,
    pub relationships: Vec<(String, String)>,
    pub roles: Vec<String>,
    pub report: Report,
    pub selection: Selection,
    pub recent: VecDeque<String>,
    pub undo: Vec<Report>,
    pub redo: Vec<Report>,
    pub clipboard: Option<Visual>,
    pub format_painter: bool,
    pub gridlines: bool,
    pub snap: bool,
    pub lock: bool,
    pub phone_layout: bool,
    pub pause_queries: bool,
    pub preset: &'static str,
    pub panes: Vec<(&'static str, bool)>,
    pub live_connection: bool,
    pub filter_pane_hidden: bool,
    pub next_group: u32,
    pub log: Vec<LogEntry>,
    /// Model changes waiting for the 300 ms debounce (applyModelChanges).
    pub change_queue: Vec<String>,
    pub change_deadline_ms: Option<f64>,
    pub now_ms: f64,
    pub batches_applied: usize,
}

pub const THEMES: [(&str, [u8; 3]); 4] = [
    ("Padrão", [0x11, 0x8D, 0xFF]),
    ("Floresta", [0x2E, 0x9E, 0x5B]),
    ("Pôr do sol", [0xE0, 0x6C, 0x2F]),
    ("Ameixa", [0x8E, 0x5C, 0xC9]),
];

/// Results of NameValidator.validateNameText / validateNameUniqueness.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NameError {
    None,
    Empty,
    TooLong,
    Restricted,
    Duplicated,
}

/// validateNameText (desktop.min.js:333395): blank after trim → Empty; longer than 512 →
/// TooLong; a table named exactly "Measures" (case-sensitive ===) → Restricted.
pub fn validate_name_text(name: &str, is_table: bool) -> NameError {
    if name.trim().is_empty() {
        NameError::Empty
    } else if name.encode_utf16().count() > MAX_NAME_LENGTH {
        NameError::TooLong
    } else if is_table && name == "Measures" {
        NameError::Restricted
    } else {
        NameError::None
    }
}

/// areNamesEquivalentInModel (desktop.min.js:333451): localeCompare with sensitivity "base",
/// so case and accents are ignored ("Valor" = "valor" = "válor").
pub fn names_equivalent(a: &str, b: &str) -> bool {
    fn fold(s: &str) -> String {
        s.chars()
            .flat_map(|c| c.to_lowercase())
            .map(|c| match c {
                'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'í' | 'ì' | 'î' | 'ï' => 'i',
                'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
                'ú' | 'ù' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                'ñ' => 'n',
                'ý' | 'ÿ' => 'y',
                c => c,
            })
            .collect()
    }
    fold(a) == fold(b)
}

/// RecentSourcesActor.truncate (desktop.min.js:179954): cut to `max` and append "...".
pub fn truncate_recent(s: &str, max: usize) -> String {
    if s.encode_utf16().count() > max {
        let cut: String = s.chars().take(max).collect();
        format!("{cut}...")
    } else {
        s.to_string()
    }
}

/// ModelingRibbonActorBase.applyModelChanges (desktop.min.js:182507): changes are queued, the
/// 300 ms timer restarts on every call, and on flush renames go after all other changes.
pub fn order_model_changes(queue: &[String]) -> Vec<String> {
    let is_rename = |c: &String| c.starts_with("entityRename") || c.starts_with("propertyRename");
    let mut out: Vec<String> = queue.iter().filter(|c| !is_rename(c)).cloned().collect();
    out.extend(queue.iter().filter(|c| is_rename(c)).cloned());
    out
}

pub fn col(name: &str, ty: &str) -> Column {
    Column {
        name: name.into(),
        data_type: ty.into(),
        format: if ty == "Decimal number" { "General".into() } else { "Text".into() },
        summarize: if ty == "Decimal number" || ty == "Whole number" { "Sum".into() } else { "None".into() },
        category: "Uncategorized".into(),
        sort_by: None,
        calculated: false,
    }
}

impl Sim {
    pub fn new() -> Self {
        let sales = Table {
            name: "Sales".into(),
            columns: vec![col("Date", "Date"), col("Product", "Text"), col("Region", "Text"), col("Amount", "Decimal number")],
            measures: vec![],
            calculated: false,
            date_table: false,
            from_query: true,
        };
        let products = Table {
            name: "Products".into(),
            columns: vec![col("Product", "Text"), col("Category", "Text"), col("Price", "Decimal number")],
            measures: vec![],
            calculated: false,
            date_table: false,
            from_query: true,
        };
        Self {
            tables: vec![sales, products],
            queries: vec!["Sales".into(), "Products".into()],
            relationships: vec![("Sales[Product]".into(), "Products[Product]".into())],
            roles: vec![],
            report: Report {
                pages: vec![Page {
                    name: "Page 1".into(),
                    visuals: vec![
                        Visual { kind: "Clustered column chart".into(), x: 0.04, y: 0.06, w: 0.44, h: 0.42, group: None, def: None, placed: true },
                        Visual { kind: "Card".into(), x: 0.52, y: 0.06, w: 0.2, h: 0.18, group: None, def: None, placed: true },
                        Visual { kind: "Table".into(), x: 0.52, y: 0.3, w: 0.44, h: 0.6, group: None, def: None, placed: true },
                    ],
                }],
                current: 0,
                theme: 0,
            },
            selection: Selection::None,
            recent: VecDeque::from(vec!["Excel workbook: sales.xlsx".to_string(), "SQL Server: srv01 / Sales".to_string()]),
            undo: vec![],
            redo: vec![],
            clipboard: None,
            format_painter: false,
            gridlines: false,
            snap: false,
            lock: false,
            phone_layout: false,
            pause_queries: false,
            preset: "Customize",
            panes: vec![
                ("filtersPane", true),
                ("bookmarksPane", false),
                ("selectionPane", false),
                ("performanceAnalyzerPane", false),
                ("syncSlicersPane", false),
                ("pageVisualsPane", false),
                ("dataPane", true),
                ("buildPane", true),
                ("formatPane", false),
            ],
            live_connection: false,
            filter_pane_hidden: false,
            next_group: 1,
            change_queue: vec![],
            change_deadline_ms: None,
            now_ms: 0.0,
            batches_applied: 0,
            log: vec![],
        }
    }

    // ---------- naming (QN.makeName / validateNameUniqueness) ----------

    fn taken(names: &[String], candidate: &str) -> bool {
        names.iter().any(|n| names_equivalent(n, candidate))
    }

    /// NameValidator.makeName (desktop.min.js:333365): "Base", then "Base 2", "Base 3"...
    /// A duplicate starts the counter at 2; a restricted name moves it 0 → 2; a name that is
    /// too long is cut by one character (at most 512) and retried without a number.
    pub fn make_name_with(base: &str, function: bool, check: impl Fn(&str) -> NameError) -> String {
        let sep = if function { "_" } else { " " };
        let mut l: String = if base.trim().is_empty() { "Item".into() } else { base.to_string() };
        let mut s: u32 = match check(&l) {
            NameError::None => return l,
            NameError::Duplicated => 2,
            _ => 0,
        };
        loop {
            let e = if s > 0 { format!("{l}{sep}{s}") } else { l.clone() };
            match check(&e) {
                NameError::None => return e,
                NameError::Duplicated | NameError::Restricted => {
                    s += 1;
                    if s == 1 {
                        s = 2;
                    }
                }
                NameError::TooLong => {
                    let n = l.chars().count();
                    l = l.chars().take(MAX_NAME_LENGTH.min(n.saturating_sub(1))).collect();
                    s = 0;
                }
                NameError::Empty => return "Item".into(),
            }
        }
    }

    /// makeName for columns, measures, roles and pages: text rules plus uniqueness in `taken`.
    pub fn make_name(base: &str, taken: &[String]) -> String {
        Self::make_name_with(base, false, |c| match validate_name_text(c, false) {
            NameError::None if Self::taken(taken, c) => NameError::Duplicated,
            e => e,
        })
    }

    /// Tables: unique among tables and M expressions (validateTableNameUniqueness),
    /// and never exactly "Measures" (validateNameText).
    fn make_table_name(&self, base: &str) -> String {
        let taken = self.table_names();
        Self::make_name_with(base, false, |c| match validate_name_text(c, true) {
            NameError::None if Self::taken(&taken, c) => NameError::Duplicated,
            e => e,
        })
    }

    fn table_names(&self) -> Vec<String> {
        self.tables.iter().map(|t| t.name.clone()).chain(self.queries.iter().cloned()).collect()
    }

    /// validateMeasureNameUniqueness (desktop.min.js:333435): the home table's columns, then
    /// every table's measures.
    fn measure_taken(&self, home: usize) -> Vec<String> {
        let mut v: Vec<String> = self.tables[home].columns.iter().map(|c| c.name.clone()).collect();
        v.extend(self.tables.iter().flat_map(|t| t.measures.iter().map(|m| m.name.clone())));
        v
    }

    /// validateColumnNameUniqueness (desktop.min.js:333415): hierarchies, columns and measures of
    /// the same table (the simulation has no hierarchies).
    fn column_taken(&self, t: usize) -> Vec<String> {
        let tb = &self.tables[t];
        tb.columns.iter().map(|c| c.name.clone()).chain(tb.measures.iter().map(|m| m.name.clone())).collect()
    }

    // ---------- selection helpers (ModelingRibbonActorBase.getSelectedTables) ----------

    pub fn selected_table(&self) -> Option<usize> {
        match self.selection {
            Selection::Table(t) | Selection::Column(t, _) | Selection::Measure(t, _) => Some(t),
            // falls back to the first visible table sorted by name
            _ => {
                let mut idx: Vec<usize> = (0..self.tables.len()).collect();
                idx.sort_by(|a, b| self.tables[*a].name.cmp(&self.tables[*b].name));
                idx.first().copied()
            }
        }
    }

    pub fn explicit_table(&self) -> Option<usize> {
        match self.selection {
            Selection::Table(t) | Selection::Column(t, _) | Selection::Measure(t, _) => Some(t),
            _ => None,
        }
    }

    pub fn selected_visual(&self) -> Option<usize> {
        if let Selection::Visual(v) = self.selection {
            if v < self.page().visuals.len() {
                return Some(v);
            }
        }
        None
    }

    pub fn page(&self) -> &Page {
        &self.report.pages[self.report.current]
    }

    /// The report canvas writes its visuals (definition, position, size) back to the current page.
    pub fn set_page_visuals(&mut self, visuals: Vec<Visual>) {
        self.page_mut().visuals = visuals;
    }

    fn page_mut(&mut self) -> &mut Page {
        let c = self.report.current;
        &mut self.report.pages[c]
    }

    /// Contextual tab visibility (bindTab: modelSelection.selectedContains(Table|Column|Measure),
    /// visual tabs while a visual is selected).
    pub fn tab_visible(&self, tab: &str) -> bool {
        match tab {
            "tableTools" => matches!(self.selection, Selection::Table(_)),
            "columnTools" => matches!(self.selection, Selection::Column(..)),
            "measureTools" => matches!(self.selection, Selection::Measure(..)),
            "visualFormatting" | "visualDataDrill" => self.selected_visual().is_some(),
            _ => true,
        }
    }

    pub fn pane_visible(&self, id: &str) -> Option<bool> {
        self.panes.iter().find(|(p, _)| *p == id).map(|(_, v)| *v)
    }

    /// Enable rules taken from the actors' isEnabled callbacks (simplified).
    pub fn enabled(&self, id: &str) -> bool {
        match id {
            "newCalcColumn" => self.explicit_table().is_some() || self.tables.len() == 1,
            "newMeasure" | "newQuickMeasure" => self.selected_table().is_some(),
            "undo" => !self.undo.is_empty(),
            "redo" => !self.redo.is_empty(),
            "paste" => self.clipboard.is_some(),
            "cut" | "copy" | "formatPainter" | "bringForward" | "bringToFront" | "sendBackward" | "sendToBack"
            | "alignLeft" | "alignCenter" | "alignRight" | "alignTop" | "alignMiddle" | "alignBottom" | "drillUp"
            | "drillDown" | "seeVisualData" | "insertSparklines" | "newVisualCalc" | "findAnomalies" | "forecast"
            | "groupVisuals" | "ungroupVisuals" | "drillFiltersOtherVisuals" | "switchToNextLevel" | "expandNextLevel"
            | "drillthrough" | "drillToDetails" => self.selected_visual().is_some(),
            "tableName" | "markAsDateTable" | "calendarOptions" => self.explicit_table().is_some(),
            "columnName" | "columnDataType" | "columnDataSummarization" | "sortByColumn" | "dataGroupsNew" => {
                matches!(self.selection, Selection::Column(..))
            }
            "measureName" | "measureHomeTable" => matches!(self.selection, Selection::Measure(..)),
            "dataFormat" | "dataFormatCurrency" | "dataFormatPercent" | "dataFormatComma" | "dataFormatDecimalDigits"
            | "dataCategory" => matches!(self.selection, Selection::Column(..) | Selection::Measure(..)),
            "enableModeling" => self.live_connection,
            "refreshVisuals" => !self.pause_queries,
            _ => true,
        }
    }

    fn snapshot(&mut self) {
        self.undo.push(self.report.clone());
        if self.undo.len() > 50 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn add_visual(&mut self, kind: &str) -> String {
        self.snapshot();
        let n = self.page().visuals.len() as f32;
        let off = (n * 0.04) % 0.3;
        self.page_mut().visuals.push(Visual { kind: kind.into(), x: 0.08 + off, y: 0.5 + off * 0.5, w: 0.3, h: 0.3, group: None, def: None, placed: false });
        let i = self.page().visuals.len() - 1;
        self.selection = Selection::Visual(i);
        format!("Novo contêiner de visual \"{kind}\" na página \"{}\"", self.page().name)
    }

    fn add_query_table(&mut self, source: &str) -> String {
        let name = self.make_table_name(source);
        self.queries.push(name.clone());
        self.tables.push(Table {
            name: name.clone(),
            columns: vec![col("Column1", "Text"), col("Value", "Decimal number")],
            measures: vec![],
            calculated: false,
            date_table: false,
            from_query: true,
        });
        let entry = format!("{source}: {name}");
        let entry = truncate_recent(&entry, RECENT_TITLE_MAX);
        self.recent.retain(|r| r != &entry);
        self.recent.push_front(entry);
        self.recent.truncate(MAX_RECENT_SOURCES);
        format!("Consulta M \"{name}\" adicionada ao pacote Mashup e carregada como tabela no modelo")
    }

    /// Runs a ribbon command against the simulated state; returns what changed.
    pub fn execute(&mut self, id: &str, label: &str, engine: &str) -> String {
        let result = if !self.enabled(id) {
            "Desabilitado no estado atual (isEnabled devolveu false)".to_string()
        } else {
            self.run(id, label)
        };
        self.log.push(LogEntry { command: format!("{label} ({id})"), engine: engine.into(), result: result.clone() });
        if self.log.len() > 200 {
            self.log.remove(0);
        }
        // Model edits travel through applyModelChanges: queued, timer restarted on every change.
        const CHANGES: [&str; 9] = ["newMeasureCreated", "newCalculatedColumnCreated", "newCalculatedTableCreated", "entityRename", "propertyRename", "setCurrencyFormatInfo", "setDefaultSummarization", "measureMove", "setFormatInfo"];
        if CHANGES.iter().any(|c| result.starts_with(c)) {
            self.change_queue.push(result.clone());
            self.change_deadline_ms = Some(self.now_ms + MODEL_CHANGE_DEBOUNCE_MS as f64);
        }
        result
    }

    /// Advances the clock; when 300 ms pass with no new change, the queue is sent as one
    /// modelAuthoringService.apply({changes}) call with renames last.
    pub fn tick(&mut self, now_ms: f64) -> Option<Vec<String>> {
        self.now_ms = now_ms;
        match self.change_deadline_ms {
            Some(d) if now_ms >= d && !self.change_queue.is_empty() => {
                let batch = order_model_changes(&self.change_queue);
                self.change_queue.clear();
                self.change_deadline_ms = None;
                self.batches_applied += 1;
                self.log.push(LogEntry {
                    command: format!("modelAuthoringService.apply (lote {})", self.batches_applied),
                    engine: "Tabular model".into(),
                    result: format!("{} mudança(s) enviadas a ModelAuthoringApply -> RouteToLocalModel -> RouteModelChangeAsync", batch.len()),
                });
                Some(batch)
            }
            _ => None,
        }
    }

    fn run(&mut self, id: &str, label: &str) -> String {
        match id {
            // ---- Home / Data (Power Query) ----
            i if i.starts_with("getData") && i != "getDataRecent" && i != "getDataRecentMore" && i != "getDataPBITemplateApps" => {
                let src = label.trim_end_matches("...").replace("Get data", "Query");
                self.add_query_table(if src.is_empty() { "Query" } else { &src })
            }
            "enterData" => self.add_query_table("Table"),
            "getDataRecent" | "getDataRecentMore" => match self.recent.front().cloned() {
                Some(r) => {
                    let base = r.split(':').next().unwrap_or("Query").trim().to_string();
                    self.add_query_table(&base)
                }
                None => "Nenhuma fonte recente".into(),
            },
            "editQueriesSplit" | "editQueries" => format!("Editor do Power Query aberto com {} consultas", self.queries.len()),
            "editQueryParameters" => "Diálogo de parâmetros do Power Query".into(),
            "editQueryVariables" => "Diálogo de variáveis do Power Query".into(),
            "editDataSourceSettings" => "Configurações da fonte de dados (Report.SetDatabase ao confirmar)".into(),
            "refreshQueries" | "refreshQueriesSplit" | "refreshSchemaAndData" | "refreshData" | "refreshSchema" => {
                let n = self.tables.iter().filter(|t| t.from_query).count();
                format!("{n} consultas reavaliadas pelo Mashup e {n} tabelas reprocessadas no Analysis Services")
            }
            // ---- Calculations (tabular model) ----
            "newMeasure" => {
                let Some(t) = self.selected_table() else { return "Sem tabela".into() };
                let name = Self::make_name("Measure", &self.measure_taken(t));
                self.tables[t].measures.push(Measure { name: name.clone(), data_type: "Whole number".into(), format: "General".into() });
                let m = self.tables[t].measures.len() - 1;
                self.selection = Selection::Measure(t, m);
                format!("newMeasureCreated {{entity: {}, name: {name}, expression: \"\", dataType: WholeNumber}}", self.tables[t].name)
            }
            "newQuickMeasure" => {
                let Some(t) = self.selected_table() else { return "Sem tabela".into() };
                let name = Self::make_name("Total Amount", &self.measure_taken(t));
                self.tables[t].measures.push(Measure { name: name.clone(), data_type: "Decimal number".into(), format: "General".into() });
                format!("Medida rápida \"{name}\" gerada em DAX e aplicada ao modelo")
            }
            "newCalcColumn" | "calculationsColumnSection" => {
                let Some(t) = self.selected_table() else { return "Sem tabela".into() };
                let name = Self::make_name("Column", &self.column_taken(t));
                let mut c = col(&name, "Text");
                c.calculated = true;
                self.tables[t].columns.push(c);
                let ci = self.tables[t].columns.len() - 1;
                self.selection = Selection::Column(t, ci);
                format!("newCalculatedColumnCreated {{entity: {}, name: {name}}}", self.tables[t].name)
            }
            "newCalcTable" => {
                let name = self.make_table_name("Table");
                self.tables.push(Table { name: name.clone(), columns: vec![], measures: vec![], calculated: true, date_table: false, from_query: false });
                self.selection = Selection::Table(self.tables.len() - 1);
                format!("newCalculatedTableCreated {{entity: {name}, expression: \"\"}}")
            }
            "newVisualCalc" => "Editor de cálculo visual aberto para o visual selecionado".into(),
            "manageRelationships" => format!("Gerenciar relações: {} relação(ões) no modelo", self.relationships.len()),
            "manageRoles" => {
                let r = Self::make_name("Role", &self.roles);
                self.roles.push(r.clone());
                format!("Função RLS \"{r}\" criada")
            }
            "viewAsRole" => format!("Exibindo como função: {}", self.roles.first().cloned().unwrap_or_else(|| "(nenhuma função)".into())),
            "markAsDateTable" | "dt_newDateTable" | "dt_editDateTable" => {
                let Some(t) = self.explicit_table().or(self.selected_table()) else { return "Sem tabela".into() };
                self.tables[t].date_table = true;
                format!("\"{}\" marcada como tabela de datas", self.tables[t].name)
            }
            "calendarOptions" => "Diálogo de opções de calendário".into(),
            "parameterNumericRange" | "whatIfParameter" | "parameters" => {
                let name = self.make_table_name("Parameter");
                self.tables.push(Table { name: name.clone(), columns: vec![col(&name, "Whole number")], measures: vec![Measure { name: format!("{name} Value"), data_type: "Whole number".into(), format: "General".into() }], calculated: true, date_table: false, from_query: false });
                format!("Tabela calculada GENERATESERIES \"{name}\" + medida de valor")
            }
            "parameterFields" => {
                let name = self.make_table_name("Parameter");
                self.tables.push(Table { name: name.clone(), columns: vec![col(&name, "Text")], measures: vec![], calculated: true, date_table: false, from_query: false });
                format!("Parâmetro de campos \"{name}\" criado")
            }
            "enableModeling" => {
                self.live_connection = false;
                "Conexão ao vivo convertida em modelo composto local".into()
            }
            // ---- Structure / formatting (contextual tabs) ----
            "tableName" => match self.explicit_table() {
                Some(t) => {
                    let new = self.make_table_name(&format!("{} renamed", self.tables[t].name));
                    let old = std::mem::replace(&mut self.tables[t].name, new.clone());
                    format!("entityRename {{before: {old}, after: {new}}} (debounce de {MODEL_CHANGE_DEBOUNCE_MS} ms)")
                }
                None => "Sem tabela".into(),
            },
            "columnDataType" => self.with_column(|c| {
                c.data_type = match c.data_type.as_str() { "Text" => "Whole number", "Whole number" => "Decimal number", "Decimal number" => "Date", _ => "Text" }.into();
                format!("setDataType -> {}", c.data_type)
            }),
            "columnDataSummarization" => self.with_column(|c| {
                c.summarize = match c.summarize.as_str() { "Sum" => "Average", "Average" => "Count", "Count" => "None", _ => "Sum" }.into();
                format!("setDefaultSummarization -> {}", c.summarize)
            }),
            "dataCategory" => self.with_column(|c| {
                c.category = match c.category.as_str() { "Uncategorized" => "City", "City" => "Country", "Country" => "Web URL", _ => "Uncategorized" }.into();
                format!("setDataCategory -> {}", c.category)
            }),
            "sortByColumn" => {
                if let Selection::Column(t, c) = self.selection {
                    let other = self.tables[t].columns.iter().enumerate().find(|(i, _)| *i != c).map(|(_, x)| x.name.clone());
                    self.tables[t].columns[c].sort_by = other.clone();
                    format!("Ordenar por coluna -> {}", other.unwrap_or_else(|| "(nenhuma)".into()))
                } else {
                    "Sem coluna".into()
                }
            }
            "dataFormat" | "dataFormatCurrency" | "dataFormatPercent" | "dataFormatComma" | "dataFormatDecimalDigits" => {
                let fmt = match id { "dataFormatCurrency" => "Currency", "dataFormatPercent" => "Percentage", "dataFormatComma" => "Thousands separator", "dataFormatDecimalDigits" => "2 decimals", _ => "General" };
                match self.selection {
                    Selection::Column(t, c) => { self.tables[t].columns[c].format = fmt.into(); format!("setFormatInfo -> {fmt}") }
                    Selection::Measure(t, m) => { self.tables[t].measures[m].format = fmt.into(); format!("setFormatInfo -> {fmt}") }
                    _ => "Sem coluna/medida".into(),
                }
            }
            "measureName" | "columnName" => match self.selection {
                Selection::Measure(t, m) => {
                    let taken = self.measure_taken(t);
                    let new = Self::make_name(&format!("{} v2", self.tables[t].measures[m].name), &taken);
                    self.tables[t].measures[m].name = new.clone();
                    format!("propertyRename -> {new}")
                }
                Selection::Column(t, c) => {
                    let taken = self.column_taken(t);
                    let new = Self::make_name(&format!("{} v2", self.tables[t].columns[c].name), &taken);
                    self.tables[t].columns[c].name = new.clone();
                    format!("propertyRename -> {new}")
                }
                _ => "Sem seleção".into(),
            },
            "measureHomeTable" => {
                if let Selection::Measure(t, m) = self.selection {
                    let dest = (t + 1) % self.tables.len();
                    let ms = self.tables[t].measures.remove(m);
                    let name = ms.name.clone();
                    self.tables[dest].measures.push(ms);
                    self.selection = Selection::Measure(dest, self.tables[dest].measures.len() - 1);
                    format!("measureMove {{property: {name}, destination: {}}}", self.tables[dest].name)
                } else {
                    "Sem medida".into()
                }
            }
            "dataGroupsNew" | "visualDataGroupNew" => {
                if let Selection::Column(t, c) = self.selection {
                    let base = format!("{} (groups)", self.tables[t].columns[c].name);
                    let name = Self::make_name(&base, &self.column_taken(t));
                    let mut g = col(&name, "Text");
                    g.calculated = true;
                    self.tables[t].columns.push(g);
                    format!("Coluna de grupo \"{name}\" criada")
                } else {
                    "Grupo criado a partir dos pontos selecionados no visual".into()
                }
            }
            // ---- Report canvas (Insert / Format) ----
            "insertVisual" => self.add_visual("Stacked column chart"),
            "insertTextbox" => self.add_visual("Text box"),
            "insertImage" => self.add_visual("Image"),
            "insertQnA" => self.add_visual("Q&A"),
            "insertKeyDrivers" => self.add_visual("Key influencers"),
            "insertDecompositionTree" => self.add_visual("Decomposition tree"),
            "insertSmartNarratives" => self.add_visual("Narrative"),
            "insertRdlVisual" => self.add_visual("Paginated report"),
            "insertPowerApps" => self.add_visual("Power Apps"),
            "insertPowerAutomate" => self.add_visual("Power Automate"),
            "insertVisualAppSource" | "insertVisualFromFile" | "insertMoreVisuals" => self.add_visual("Custom visual"),
            "insertBlankPage" | "insertNewPage" => {
                self.snapshot();
                let names: Vec<String> = self.report.pages.iter().map(|p| p.name.clone()).collect();
                let name = Self::make_name("Page", &names);
                let name = if name == "Page" { "Page 2".to_string() } else { name };
                self.report.pages.push(Page { name: name.clone(), visuals: vec![] });
                self.report.current = self.report.pages.len() - 1;
                self.selection = Selection::None;
                format!("Nova seção \"{name}\" no relatório")
            }
            "insertDuplicatePage" => {
                self.snapshot();
                let mut p = self.page().clone();
                p.name = format!("Duplicate of {}", p.name);
                let name = p.name.clone();
                self.report.pages.insert(self.report.current + 1, p);
                self.report.current += 1;
                format!("Página duplicada: \"{name}\"")
            }
            i if i.starts_with("insert") && (i.ends_with("Button") || i.ends_with("Arrow") || i.ends_with("Slicers") || i.ends_with("Navigator") || i == "insertButtons") => self.add_visual(&format!("Button: {label}")),
            "insertRectangle" | "insertOval" | "insertLine" | "insertTriangle" | "insertShapes" => self.add_visual(&format!("Shape: {label}")),
            "insertSparklines" => "Sparkline adicionada à consulta do visual".into(),
            "cut" => {
                let Some(v) = self.selected_visual() else { return "Nada selecionado".into() };
                self.snapshot();
                self.clipboard = Some(self.page_mut().visuals.remove(v));
                self.selection = Selection::None;
                "Visual recortado para a área de transferência".into()
            }
            "copy" => {
                let Some(v) = self.selected_visual() else { return "Nada selecionado".into() };
                self.clipboard = Some(self.page().visuals[v].clone());
                "Visual copiado".into()
            }
            "paste" => {
                let Some(mut v) = self.clipboard.clone() else { return "Área de transferência vazia".into() };
                self.snapshot();
                v.x = (v.x + 0.03).min(0.7);
                v.y = (v.y + 0.03).min(0.7);
                self.page_mut().visuals.push(v);
                self.selection = Selection::Visual(self.page().visuals.len() - 1);
                "Visual colado na página atual".into()
            }
            "formatPainter" => {
                self.format_painter = !self.format_painter;
                format!("Pincel de formatação {}", if self.format_painter { "ligado" } else { "desligado" })
            }
            "undo" => match self.undo.pop() {
                Some(r) => { self.redo.push(std::mem::replace(&mut self.report, r)); self.selection = Selection::None; "Desfeito".into() }
                None => "Nada para desfazer".into(),
            },
            "redo" => match self.redo.pop() {
                Some(r) => { self.undo.push(std::mem::replace(&mut self.report, r)); "Refeito".into() }
                None => "Nada para refazer".into(),
            },
            "bringForward" | "bringToFront" | "sendBackward" | "sendToBack" => {
                let Some(v) = self.selected_visual() else { return "Nada selecionado".into() };
                self.snapshot();
                let vis = self.page_mut().visuals.remove(v);
                let len = self.page().visuals.len();
                let at = match id { "bringToFront" => len, "sendToBack" => 0, "bringForward" => (v + 1).min(len), _ => v.saturating_sub(1) };
                self.page_mut().visuals.insert(at, vis);
                self.selection = Selection::Visual(at);
                format!("Ordem z alterada (posição {at})")
            }
            "alignLeft" | "alignCenter" | "alignRight" | "alignTop" | "alignMiddle" | "alignBottom" => {
                let Some(v) = self.selected_visual() else { return "Nada selecionado".into() };
                self.snapshot();
                let vis = &mut self.page_mut().visuals[v];
                match id {
                    "alignLeft" => vis.x = 0.02,
                    "alignCenter" => vis.x = (1.0 - vis.w) / 2.0,
                    "alignRight" => vis.x = 0.98 - vis.w,
                    "alignTop" => vis.y = 0.02,
                    "alignMiddle" => vis.y = (1.0 - vis.h) / 2.0,
                    _ => vis.y = 0.98 - vis.h,
                }
                "Visual alinhado na página".into()
            }
            "distributeHorizontally" | "distributeVertically" => {
                let n = self.page().visuals.len();
                if n < 3 { return "Precisa de 3 ou mais itens (regra: nem 0 nem 2 selecionados)".into() }
                self.snapshot();
                let horiz = id == "distributeHorizontally";
                for (i, v) in self.page_mut().visuals.iter_mut().enumerate() {
                    let p = 0.02 + i as f32 * (0.96 / n as f32);
                    if horiz { v.x = p } else { v.y = p }
                }
                "Visuais distribuídos".into()
            }
            "groupVisuals" | "mergeVisuals" => {
                let Some(v) = self.selected_visual() else { return "Nada selecionado".into() };
                let g = self.next_group;
                self.next_group += 1;
                self.page_mut().visuals[v].group = Some(g);
                format!("Grupo {g} criado")
            }
            "ungroupVisuals" => {
                let Some(v) = self.selected_visual() else { return "Nada selecionado".into() };
                self.page_mut().visuals[v].group = None;
                "Grupo desfeito".into()
            }
            // ---- View ----
            "showGridlines" => { self.gridlines = !self.gridlines; format!("Linhas de grade: {}", self.gridlines) }
            "snapToGrid" => { self.snap = !self.snap; format!("Ajustar à grade: {}", self.snap) }
            "lockObjects" => { self.lock = !self.lock; format!("Bloquear objetos: {}", self.lock) }
            "phoneLayout" => { self.phone_layout = !self.phone_layout; format!("Layout móvel: {}", self.phone_layout) }
            "themeGalleryPreview" | "browseForThemes" => {
                self.report.theme = (self.report.theme + 1) % THEMES.len();
                format!("Tema do relatório -> {}", THEMES[self.report.theme].0)
            }
            "filtersPane" => {
                self.filter_pane_hidden = !self.filter_pane_hidden;
                self.toggle_pane("filtersPane");
                format!("filterPaneHiddenInEditMode = {}", self.filter_pane_hidden)
            }
            p if p.ends_with("Pane") => self.toggle_pane(p),
            // ---- Optimize ----
            "togglePauseQueryVisuals" => { self.pause_queries = !self.pause_queries; format!("Consultas dos visuais {}", if self.pause_queries { "pausadas" } else { "retomadas" }) }
            "refreshVisuals" => format!("{} consultas DAX reenviadas ao motor", self.page().visuals.len()),
            "optimizationPresetsPerformance" => { self.preset = "Query reduction"; "Preset: redução de consultas".into() }
            "optimizationPresetsInteractivity" => { self.preset = "Interactivity"; "Preset: interatividade".into() }
            "optimizationPresetsCustomize" => { self.preset = "Customize"; "Preset: personalizado".into() }
            "insertApplyAllSlicersButton" => self.add_visual("Button: Apply all slicers"),
            // ---- Visual data / drill ----
            "drillUp" | "drillDown" | "switchToNextLevel" | "expandNextLevel" | "drillthrough" | "drillToDetails" | "seeVisualData" | "drillFiltersOtherVisuals" | "editVisualInteractions" => {
                format!("{label}: estado de drill do visual alterado; nova consulta DAX ao Analysis Services")
            }
            "findAnomalies" | "forecast" => format!("{label}: objeto analítico adicionado ao visual"),
            // ---- Share / Help / Copilot ----
            "publish" => "Diálogo Publicar (salva o .pbix e envia ao workspace)".into(),
            _ => format!("{label}: ação registrada (sem efeito no modelo simulado)"),
        }
    }

    fn toggle_pane(&mut self, id: &str) -> String {
        if let Some(p) = self.panes.iter_mut().find(|(p, _)| *p == id) {
            p.1 = !p.1;
            format!("Painel {id}: {}", if p.1 { "visível" } else { "oculto" })
        } else {
            format!("Painel {id}")
        }
    }

    fn with_column(&mut self, f: impl FnOnce(&mut Column) -> String) -> String {
        if let Selection::Column(t, c) = self.selection {
            f(&mut self.tables[t].columns[c])
        } else {
            "Sem coluna".into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_follow_makename() {
        let taken = vec!["Measure".to_string(), "Measure 2".to_string()];
        assert_eq!(Sim::make_name("Measure", &taken), "Measure 3");
        assert_eq!(Sim::make_name("Column", &taken), "Column");
    }

    #[test]
    fn names_ignore_case_and_accents() {
        let taken = vec!["Média".to_string()];
        assert_eq!(Sim::make_name("media", &taken), "media 2");
        assert_eq!(Sim::make_name("MÉDIA", &taken), "MÉDIA 2");
    }

    #[test]
    fn measures_is_restricted_for_tables_only() {
        let s = Sim::new();
        assert_eq!(s.make_table_name("Measures"), "Measures 2");
        assert_eq!(s.make_table_name("measures"), "measures");
        assert_eq!(Sim::make_name("Measures", &[]), "Measures");
    }

    #[test]
    fn too_long_names_are_cut() {
        let long = "a".repeat(600);
        let n = Sim::make_name(&long, &[]);
        assert_eq!(n.len(), 512);
        assert_eq!(validate_name_text("   ", false), NameError::Empty);
    }

    #[test]
    fn recent_titles_get_ellipsis() {
        let t = "x".repeat(120);
        assert_eq!(truncate_recent(&t, 100), format!("{}...", "x".repeat(100)));
        assert_eq!(truncate_recent("short", 100), "short");
    }

    #[test]
    fn debounce_sends_one_batch_with_renames_last() {
        let mut s = Sim::new();
        s.change_queue = vec!["entityRename a".into(), "newMeasureCreated b".into(), "propertyRename c".into(), "setDefaultSummarization d".into()];
        s.change_deadline_ms = Some(300.0);
        assert!(s.tick(299.0).is_none());
        let b = s.tick(300.0).unwrap();
        assert_eq!(b, vec!["newMeasureCreated b", "setDefaultSummarization d", "entityRename a", "propertyRename c"]);
    }

    #[test]
    fn new_measure_goes_to_selected_table() {
        let mut s = Sim::new();
        s.selection = Selection::Table(1);
        s.execute("newMeasure", "New measure", "tabular");
        assert_eq!(s.tables[1].measures[0].name, "Measure");
        s.selection = Selection::Table(0);
        s.execute("newMeasure", "New measure", "tabular");
        assert_eq!(s.tables[0].measures[0].name, "Measure 2");
    }
}
