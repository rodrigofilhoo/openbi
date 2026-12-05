//! The ribbon map extracted from Power BI Desktop (see docs/ and MECHANICS.md).
//! Loaded from data/ribbon.json, which is generated from the evidence.

use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct RibbonMap {
    pub architecture: Vec<String>,
    pub tabs: Vec<Tab>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Tab {
    pub id: String,
    pub title: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub source: String,
    pub groups: Vec<Group>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Group {
    pub id: String,
    pub title: String,
    pub commands: Vec<Command>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Command {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub tooltip: Option<String>,
    pub actor: Option<String>,
    pub js_handler: Option<String>,
    pub bridge: Option<String>,
    pub dotnet: Option<String>,
    pub engine: String,
    #[serde(default)]
    pub estimated: bool,
    pub inputs: Option<String>,
    pub state_change: Option<String>,
    pub outputs: Option<String>,
    #[serde(default)]
    pub items: Vec<Command>,
}

impl Command {
    pub fn is_container(&self) -> bool {
        !self.items.is_empty()
    }
}

/// Coarse engine family used for colours and the legend.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Engine {
    Mashup,
    Tabular,
    Report,
    Query,
    Ui,
    Web,
    Service,
    Clipboard,
    Other,
}

impl Engine {
    pub fn of(text: &str) -> Engine {
        let t = text.to_ascii_lowercase();
        if t.starts_with("power query") {
            Engine::Mashup
        } else if t.starts_with("tabular") || t.starts_with("q&a") {
            Engine::Tabular
        } else if t.starts_with("report query") {
            Engine::Query
        } else if t.starts_with("report clipboard") {
            Engine::Clipboard
        } else if t.starts_with("report") {
            Engine::Report
        } else if t.starts_with("ui only") {
            Engine::Ui
        } else if t.starts_with("default browser") {
            Engine::Web
        } else if t.contains("service") || t.contains("copilot") || t.contains("information protection") {
            Engine::Service
        } else {
            Engine::Other
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Engine::Mashup => "Power Query / Mashup",
            Engine::Tabular => "Modelo tabular (TOM -> msmdsrv)",
            Engine::Report => "Relatório / visuais",
            Engine::Query => "Consultas DAX dos visuais",
            Engine::Ui => "Só interface",
            Engine::Web => "Navegador (links)",
            Engine::Service => "Serviço na nuvem",
            Engine::Clipboard => "Área de transferência",
            Engine::Other => "Outro",
        }
    }

    pub fn color(self) -> egui::Color32 {
        use egui::Color32 as C;
        match self {
            Engine::Mashup => C::from_rgb(0xE8, 0xA3, 0x17),
            Engine::Tabular => C::from_rgb(0x2E, 0x9E, 0x5B),
            Engine::Report => C::from_rgb(0x2F, 0x7B, 0xD6),
            Engine::Query => C::from_rgb(0xE0, 0x6C, 0x2F),
            Engine::Ui => C::from_rgb(0x8A, 0x8F, 0x98),
            Engine::Web => C::from_rgb(0x8E, 0x5C, 0xC9),
            Engine::Service => C::from_rgb(0x1A, 0x9C, 0xA8),
            Engine::Clipboard => C::from_rgb(0x5A, 0x6B, 0x82),
            Engine::Other => C::from_rgb(0x70, 0x70, 0x70),
        }
    }

    pub const ALL: [Engine; 8] = [
        Engine::Mashup,
        Engine::Tabular,
        Engine::Report,
        Engine::Query,
        Engine::Ui,
        Engine::Web,
        Engine::Service,
        Engine::Clipboard,
    ];
}

pub fn load() -> RibbonMap {
    serde_json::from_str(include_str!("../data/ribbon.json")).expect("data/ribbon.json is valid")
}

/// Finds a command (or menu item) anywhere in the map.
pub fn find<'a>(map: &'a RibbonMap, id: &str) -> Option<(&'a Tab, &'a Group, &'a Command)> {
    fn walk<'a>(c: &'a Command, id: &str) -> Option<&'a Command> {
        if c.id == id {
            return Some(c);
        }
        c.items.iter().find_map(|i| walk(i, id))
    }
    for t in &map.tabs {
        for g in &t.groups {
            for c in &g.commands {
                if let Some(found) = walk(c, id) {
                    return Some((t, g, found));
                }
            }
        }
    }
    None
}
