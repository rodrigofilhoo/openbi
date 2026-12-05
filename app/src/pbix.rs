//! Power BI file import, compatibility and save (.pbix, .pbit, .pbip, .pbir, .pbids, .xlsx).
//!
//! Own implementation of the rules read from Microsoft.PowerBI.Packaging.dll (PowerBIPackager,
//! PowerBIPackagingUtils, PowerBIPackageCompositePart, SecurityBindingsPackagePart,
//! ReportSettingsUtils, ConnectionsSettingsUtils, PBIProjectConstants) and
//! Microsoft.PowerBI.Client.Windows.dll (Files, TemplateManager, DataSourceFileManager,
//! ExcelImporter, AutoRecoveryManager) and PBIDesktop.exe CommandLine.GetFileType.
//! See MECHANICS.md, section "Arquivos". No Microsoft code is copied here.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// ---------------------------------------------------------------- ZIP (the OPC container)

#[derive(Clone, Debug)]
pub struct ZipEntry {
    pub name: String,
    pub deflated: bool,
    pub compressed_size: u64,
    pub data: Vec<u8>,
}

fn u16le(b: &[u8], o: usize) -> Result<u16, String> {
    b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]])).ok_or_else(|| "arquivo ZIP truncado".to_string())
}
fn u32le(b: &[u8], o: usize) -> Result<u32, String> {
    b.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok_or_else(|| "arquivo ZIP truncado".to_string())
}
fn u64le(b: &[u8], o: usize) -> Result<u64, String> {
    b.get(o..o + 8).map(|s| u64::from_le_bytes(s.try_into().unwrap())).ok_or_else(|| "arquivo ZIP truncado".to_string())
}

/// Reads every entry of a ZIP file (stored or deflate, ZIP64 aware).
pub fn zip_read(b: &[u8]) -> Result<Vec<ZipEntry>, String> {
    if b.len() < 22 {
        return Err("não é um pacote ZIP/OPC (arquivo curto demais)".into());
    }
    let min = b.len().saturating_sub(65_557);
    let eocd = (min..=b.len() - 22).rev().find(|&i| b[i..i + 4] == [0x50, 0x4B, 0x05, 0x06]).ok_or("não é um pacote ZIP/OPC (fim do diretório central não encontrado)")?;
    let mut count = u16le(b, eocd + 10)? as u64;
    let mut cd = u32le(b, eocd + 16)? as u64;
    if (count == 0xFFFF || cd == 0xFFFF_FFFF) && eocd >= 20 && b[eocd - 20..eocd - 16] == [0x50, 0x4B, 0x06, 0x07] {
        let z = u64le(b, eocd - 12)? as usize;
        if b.get(z..z + 4) == Some(&[0x50, 0x4B, 0x06, 0x06]) {
            count = u64le(b, z + 32)?;
            cd = u64le(b, z + 48)?;
        }
    }
    let mut out = Vec::with_capacity(count.min(100_000) as usize);
    let mut p = cd as usize;
    for _ in 0..count {
        if b.get(p..p + 4) != Some(&[0x50, 0x4B, 0x01, 0x02]) {
            return Err("diretório central do ZIP danificado".into());
        }
        let method = u16le(b, p + 10)?;
        let mut csize = u32le(b, p + 20)? as u64;
        let mut usize_ = u32le(b, p + 24)? as u64;
        let nlen = u16le(b, p + 28)? as usize;
        let elen = u16le(b, p + 30)? as usize;
        let clen = u16le(b, p + 32)? as usize;
        let mut off = u32le(b, p + 42)? as u64;
        let name = String::from_utf8_lossy(b.get(p + 46..p + 46 + nlen).ok_or("nome truncado")?).to_string();
        // ZIP64 extra field: the 0xFFFFFFFF values follow in order usize, csize, offset
        let mut e = p + 46 + nlen;
        let end = e + elen;
        while e + 4 <= end {
            let id = u16le(b, e)?;
            let sz = u16le(b, e + 2)? as usize;
            if id == 1 {
                let mut q = e + 4;
                if usize_ == 0xFFFF_FFFF {
                    usize_ = u64le(b, q)?;
                    q += 8;
                }
                if csize == 0xFFFF_FFFF {
                    csize = u64le(b, q)?;
                    q += 8;
                }
                if off == 0xFFFF_FFFF {
                    off = u64le(b, q)?;
                }
            }
            e += 4 + sz;
        }
        p = end + clen;
        let lo = off as usize;
        if b.get(lo..lo + 4) != Some(&[0x50, 0x4B, 0x03, 0x04]) {
            return Err(format!("cabeçalho local de {name} danificado"));
        }
        let start = lo + 30 + u16le(b, lo + 26)? as usize + u16le(b, lo + 28)? as usize;
        let raw = b.get(start..start + csize as usize).ok_or_else(|| format!("{name} truncado"))?;
        let data = match method {
            0 => raw.to_vec(),
            8 => {
                let mut d = Vec::with_capacity(usize_.min(1 << 30) as usize);
                flate2::read::DeflateDecoder::new(raw).read_to_end(&mut d).map_err(|e| format!("{name}: {e}"))?;
                d
            }
            m => return Err(format!("{name}: compressão ZIP {m} não suportada")),
        };
        if !name.ends_with('/') {
            out.push(ZipEntry { name, deflated: method == 8, compressed_size: csize, data });
        }
    }
    Ok(out)
}

/// Writes a ZIP: deflate unless `deflate` is false (DataModel is written NotCompressed).
pub fn zip_write(entries: &[(String, Vec<u8>, bool)]) -> Result<Vec<u8>, String> {
    let mut out: Vec<u8> = vec![];
    let mut central: Vec<u8> = vec![];
    for (name, data, deflate) in entries {
        let crc = crc32fast::hash(data);
        let body = if *deflate {
            let mut enc = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            enc.write_all(data).map_err(|e| e.to_string())?;
            enc.finish().map_err(|e| e.to_string())?
        } else {
            data.clone()
        };
        if out.len() as u64 + body.len() as u64 > u32::MAX as u64 || data.len() as u64 > u32::MAX as u64 {
            return Err("arquivo maior que 4 GB: o gravador do Open BI não escreve ZIP64".into());
        }
        let off = out.len() as u32;
        let method: u16 = if *deflate { 8 } else { 0 };
        let n = name.as_bytes();
        let mut h = vec![];
        h.extend_from_slice(&[0x50, 0x4B, 0x03, 0x04]);
        h.extend_from_slice(&20u16.to_le_bytes());
        h.extend_from_slice(&0u16.to_le_bytes());
        h.extend_from_slice(&method.to_le_bytes());
        h.extend_from_slice(&0u32.to_le_bytes()); // time/date
        h.extend_from_slice(&crc.to_le_bytes());
        h.extend_from_slice(&(body.len() as u32).to_le_bytes());
        h.extend_from_slice(&(data.len() as u32).to_le_bytes());
        h.extend_from_slice(&(n.len() as u16).to_le_bytes());
        h.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&h);
        out.extend_from_slice(n);
        out.extend_from_slice(&body);
        central.extend_from_slice(&[0x50, 0x4B, 0x01, 0x02]);
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&h[4..30]);
        central.extend_from_slice(&0u16.to_le_bytes()); // comment
        central.extend_from_slice(&0u16.to_le_bytes()); // disk
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attr
        central.extend_from_slice(&0u32.to_le_bytes()); // external attr
        central.extend_from_slice(&off.to_le_bytes());
        central.extend_from_slice(n);
    }
    let cd = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06, 0, 0, 0, 0]);
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    Ok(out)
}

// ---------------------------------------------------------------- text encodings

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Enc {
    /// .NET Encoding.Unicode (UTF-16LE, no BOM): GetContentAsString default and every
    /// StreamablePowerBIPackagePartContent(string) part.
    Utf16,
    /// Connections (ConnectionsSettingsUtils.JsonContentEncoding = UTF8) and the PBIR/PBIP files
    /// (PBIProjectConstants.SafeUtf8NoBom).
    Utf8,
    Binary,
}

fn looks_utf16(b: &[u8]) -> bool {
    let n = b.len().min(64);
    n >= 2 && b.iter().take(n).skip(1).step_by(2).filter(|&&x| x == 0).count() * 4 >= n
}

/// Decodes a part as text: a BOM wins (PowerBIPackagingUtils.KnownBoms), otherwise the part's
/// own encoding; bytes that clearly are (or aren't) UTF-16 override it, for files written by
/// other tools.
pub fn decode_text(b: &[u8], enc: Enc) -> String {
    if b.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(&b[3..]).into_owned();
    }
    if b.starts_with(&[0xFF, 0xFE]) {
        return utf16le(&b[2..]);
    }
    if b.starts_with(&[0xFE, 0xFF]) {
        let u: Vec<u16> = b[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&u);
    }
    let _ = enc;
    if looks_utf16(b) {
        utf16le(b)
    } else {
        String::from_utf8_lossy(b).into_owned()
    }
}

fn utf16le(b: &[u8]) -> String {
    let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16_lossy(&u)
}

pub fn encode_utf16(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect()
}

// ---------------------------------------------------------------- part catalogue

/// One known part of a .pbix/.pbit (PowerBIPackager.GetPackagePart / GetPackageCompositePart).
pub struct PartRule {
    pub path: &'static str,
    pub enum_name: &'static str,
    pub optional: bool,
    pub composite: bool,
    pub enc: Enc,
    /// CompressionOption: only DataModel is NotCompressed.
    pub compressed: bool,
    pub what: &'static str,
}

pub const PART_RULES: &[PartRule] = &[
    PartRule { path: "/Version", enum_name: "Version", optional: false, composite: false, enc: Enc::Utf16, compressed: true, what: "versão do formato (texto UTF-16, ex.: 1.28)" },
    PartRule { path: "/DataMashup", enum_name: "Mashup", optional: true, composite: false, enc: Enc::Binary, compressed: true, what: "consultas Power Query (MS-QDEFF com um ZIP interno: Formulas/Section1.m)" },
    PartRule { path: "/DataModelSchema", enum_name: "DataModelSchema", optional: true, composite: false, enc: Enc::Utf16, compressed: true, what: "modelo tabular em JSON (TOM/BIM), sem dados: é o que o .pbit leva" },
    PartRule { path: "/DataModel", enum_name: "DataModel", optional: true, composite: false, enc: Enc::Binary, compressed: false, what: "banco do Analysis Services com os dados (ABF em XPress9, gravado sem compressão ZIP)" },
    PartRule { path: "/DiagramLayout", enum_name: "DiagramLayout", optional: true, composite: false, enc: Enc::Utf16, compressed: true, what: "posições das tabelas na exibição de modelo" },
    PartRule { path: "/DiagramState", enum_name: "DiagramState", optional: true, composite: false, enc: Enc::Utf16, compressed: true, what: "estado do diagrama (versões antigas)" },
    PartRule { path: "/UnappliedChanges", enum_name: "UnappliedChanges", optional: true, composite: false, enc: Enc::Utf16, compressed: true, what: "consultas editadas e ainda não aplicadas (JSON desde 1.30)" },
    PartRule { path: "/Report/Layout", enum_name: "ReportDocument", optional: true, composite: false, enc: Enc::Utf16, compressed: true, what: "relatório: páginas (sections) e visuais (visualContainers) em JSON" },
    PartRule { path: "/Report/LinguisticSchema", enum_name: "ReportLinguisticSchema", optional: true, composite: false, enc: Enc::Utf16, compressed: true, what: "sinônimos do Q&A" },
    PartRule { path: "/Metadata", enum_name: "ReportMetadata", optional: true, composite: false, enc: Enc::Utf16, compressed: true, what: "metadados (Version 5, descrição, relações automáticas); binário antes de 1.19" },
    PartRule { path: "/Settings", enum_name: "ReportSettings", optional: true, composite: false, enc: Enc::Utf16, compressed: true, what: "configurações do relatório (JSON Version 4 desde 1.19, binário antes)" },
    PartRule { path: "/SecurityBindings", enum_name: "SecuirtyBindings", optional: true, composite: false, enc: Enc::Binary, compressed: true, what: "assinatura DPAPI de Layout, Connections, Settings e MobileState (versão 3)" },
    PartRule { path: "/Connections", enum_name: "Connections", optional: true, composite: false, enc: Enc::Utf8, compressed: true, what: "conexões ao vivo (JSON UTF-8, Version 1 a 6)" },
    PartRule { path: "/Report/CustomVisuals", enum_name: "CustomVisuals", optional: true, composite: true, enc: Enc::Binary, compressed: true, what: "visuais personalizados importados (.pbiviz)" },
    PartRule { path: "/Report/StaticResources", enum_name: "StaticResources", optional: true, composite: true, enc: Enc::Utf8, compressed: true, what: "temas, imagens e recursos (SharedResources e RegisteredResources)" },
    PartRule { path: "/docProps/custom.xml", enum_name: "CustomProperties", optional: true, composite: false, enc: Enc::Utf8, compressed: true, what: "propriedades personalizadas (máximo 2 MB)" },
    PartRule { path: "/Report/MobileState", enum_name: "ReportMobileState", optional: true, composite: false, enc: Enc::Utf16, compressed: true, what: "layout de celular" },
    PartRule { path: "/DAXQueries", enum_name: "DaxQueryView", optional: true, composite: true, enc: Enc::Utf8, compressed: true, what: "abas da exibição de consulta DAX (1.31)" },
    PartRule { path: "/TMDLScripts", enum_name: "TmdlView", optional: true, composite: true, enc: Enc::Utf8, compressed: true, what: "scripts da exibição TMDL (1.33)" },
    PartRule { path: "/Report/definition", enum_name: "Exploration", optional: true, composite: true, enc: Enc::Utf8, compressed: true, what: "relatório no formato aprimorado PBIR (1.32): pages/, visuals/, report.json" },
    PartRule { path: "/Copilot", enum_name: "Copilot", optional: true, composite: true, enc: Enc::Utf16, compressed: true, what: "configuração do Copilot (1.35/1.36)" },
    PartRule { path: "/VerifiedAnswers", enum_name: "VerifiedAnswers", optional: true, composite: true, enc: Enc::Utf8, compressed: true, what: "respostas verificadas (1.34)" },
];

/// Valid file versions (PowerBIPackager.ValidVersions): 0.1, 1.0 ... 1.36.
pub fn valid_versions() -> Vec<String> {
    let mut v = vec!["0.1".to_string()];
    v.extend((0..=36).map(|m| format!("1.{m}")));
    v
}
/// PowerBIPackager.CurrentVersion
pub const CURRENT_VERSION: &str = "1.28";
/// PowerBIPackager.V3ModelsVersion: Settings/Metadata became JSON
pub const V3_MODELS_VERSION: (u32, u32) = (1, 19);
/// PowerBIPackager.c_maxCustomPropertiesSizeInBytes
pub const MAX_CUSTOM_PROPERTIES: usize = 2_097_152;

pub fn rule_for(part: &str) -> Option<&'static PartRule> {
    let p = if part.starts_with('/') { part.to_string() } else { format!("/{part}") };
    PART_RULES.iter().find(|r| if r.composite { p.to_lowercase().starts_with(&format!("{}/", r.path.to_lowercase())) } else { p.eq_ignore_ascii_case(r.path) })
}

fn parse_version(s: &str) -> Option<(u32, u32)> {
    let mut it = s.trim().split('.');
    Some((it.next()?.parse().ok()?, it.next().unwrap_or("0").parse().ok()?))
}

/// PowerBIPackager.ValidateVersion: in the list, otherwise "newer" when above the maximum.
pub fn validate_version(s: &str) -> Result<(u32, u32), String> {
    if valid_versions().iter().any(|v| v == s) {
        return Ok(parse_version(s).unwrap());
    }
    match parse_version(s) {
        Some(v) if v > (1, 36) => Err(format!("O arquivo foi salvo por uma versão mais nova do Power BI (formato {s}).")),
        _ => Err(format!("'{s}' is not a valid .pbix file version number.")),
    }
}

// ---------------------------------------------------------------- what Power BI opens

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FileKind {
    Xlsx,
    Pbit,
    AutoRecover,
    Pbids,
    Pbip,
    Pbir,
    Diagnostics,
    Pbix,
}

impl FileKind {
    pub fn label(self) -> &'static str {
        match self {
            FileKind::Xlsx => "Pasta de trabalho do Excel (importar Power Pivot)",
            FileKind::Pbit => "Modelo do Power BI (.pbit)",
            FileKind::AutoRecover => "Arquivo recuperado automaticamente (~$...pbix)",
            FileKind::Pbids => "Arquivo de fonte de dados (.pbids)",
            FileKind::Pbip => "Projeto do Power BI (.pbip)",
            FileKind::Pbir => "Relatório de projeto (.pbir)",
            FileKind::Diagnostics => "Pacote de diagnóstico (.zip)",
            FileKind::Pbix => "Arquivo do Power BI Desktop (.pbix)",
        }
    }
}

/// CommandLine.GetFileType order: ExcelImporter (.xlsx), TemplateManager (.pbit),
/// AutoRecoveryManager (~$*.pbix), DataSourceFileManager (.pbids), Files.IsProjectPath (.pbip),
/// Files.IsReportPath (.pbir), Files.IsDiagnosticsPackage (.zip), otherwise .pbix.
pub fn file_kind(path: &Path) -> FileKind {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    match ext.as_str() {
        "xlsx" => FileKind::Xlsx,
        "pbit" => FileKind::Pbit,
        "pbix" if name.starts_with("~$") => FileKind::AutoRecover,
        "pbids" => FileKind::Pbids,
        "pbip" => FileKind::Pbip,
        "pbir" => FileKind::Pbir,
        "zip" => FileKind::Diagnostics,
        _ => FileKind::Pbix,
    }
}

/// Files.AllPowerBIFilesFilter (*.pbix;*.pbit;*.pbip;*.pbir) plus what the command line accepts.
pub const OPEN_EXTENSIONS: &[&str] = &["pbix", "pbit", "pbip", "pbir", "pbids", "xlsx", "zip"];

// ---------------------------------------------------------------- the opened document

#[derive(Clone, Debug)]
pub struct Part {
    /// OPC part name with a leading '/' (or a path relative to the project folder)
    pub name: String,
    pub data: Vec<u8>,
    pub deflated: bool,
    pub compressed_size: u64,
}

#[derive(Clone, Debug, Default)]
pub struct PageDoc {
    pub name: String,
    pub display_name: String,
    pub width: f32,
    pub height: f32,
    /// visual containers with `config` already parsed into an object
    pub visuals: Vec<Value>,
}

#[derive(Clone, Debug, Default)]
pub struct ModelTable {
    pub name: String,
    pub hidden: bool,
    pub columns: Vec<(String, String, bool)>, // name, data type, calculated
    pub measures: Vec<(String, String)>,      // name, expression
}

#[derive(Clone, Debug)]
pub struct Doc {
    pub path: PathBuf,
    pub kind: FileKind,
    pub parts: Vec<Part>,
    pub content_types: Option<String>,
    pub version: Option<String>,
    pub problems: Vec<String>,
    pub notes: Vec<String>,
    /// the original Report/Layout (or report.json), kept to write back what Open BI doesn't edit
    pub layout: Option<Value>,
    pub pages: Vec<PageDoc>,
    pub model: Option<Value>,
    pub tables: Vec<ModelTable>,
    pub relationships: Vec<(String, String)>,
    pub m_code: Option<String>,
    pub queries: Vec<String>,
    pub pbids: Option<Value>,
}

impl Doc {
    fn new(path: &Path, kind: FileKind) -> Self {
        Doc { path: path.to_path_buf(), kind, parts: vec![], content_types: None, version: None, problems: vec![], notes: vec![], layout: None, pages: vec![], model: None, tables: vec![], relationships: vec![], m_code: None, queries: vec![], pbids: None }
    }

    pub fn part(&self, name: &str) -> Option<&Part> {
        self.parts.iter().find(|p| p.name.eq_ignore_ascii_case(name))
    }

    pub fn text(&self, name: &str) -> Option<String> {
        let p = self.part(name)?;
        let enc = rule_for(&p.name).map(|r| r.enc).unwrap_or(Enc::Utf8);
        Some(decode_text(&p.data, enc))
    }

    /// One line describing a part for the parts table.
    pub fn describe(&self, p: &Part) -> String {
        match rule_for(&p.name) {
            Some(r) => format!("{} · {}", r.enum_name, r.what),
            None if p.name == "/[Content_Types].xml" => "tipos de conteúdo do pacote OPC".into(),
            None => "parte sem regra própria (mantida como está ao salvar)".into(),
        }
    }

    /// Readable text of a part: JSON pretty-printed (with nested JSON strings expanded),
    /// DataMashup as its M code, binary parts as a hex summary.
    pub fn preview(&self, p: &Part) -> String {
        if p.name.eq_ignore_ascii_case("/DataMashup") {
            return match mashup_formulas(&p.data) {
                Ok(m) => m,
                Err(e) => format!("DataMashup não lido: {e}"),
            };
        }
        if p.name.eq_ignore_ascii_case("/DataModel") {
            let walk = match abf_blocks(&p.data) {
                Some(a) => format!(
                    "Assinatura: \"{ABF_XPRESS9_SIGNATURE}\" (cabeçalho de {ABF_HEADER_BYTES} bytes)\nBlocos XPress9: {} · comprimido {:.1} MB · banco ABF descomprimido {:.1} MB (cada bloco até 2 MB){}",
                    a.blocks,
                    a.compressed as f64 / 1048576.0,
                    a.original as f64 / 1048576.0,
                    a.error.map(|e| format!("\nProblema: {e}")).unwrap_or_default()
                ),
                None => "Sem a assinatura XPress9: banco ABF sem compressão ou formato desconhecido.".into(),
            };
            return format!(
                "{} bytes. Banco do Analysis Services (backup ABF), comprimido em XPress9 pelo motor msmdsrv.exe.\n{walk}\nPrimeiros bytes: {}\nO Open BI lê a estrutura dos blocos, mas ainda não descomprime o XPress9: o modelo vem do DataModelSchema (.pbit) ou dos campos que os visuais usam.",
                p.data.len(),
                hex_head(&p.data, 48)
            );
        }
        let binary_rule = rule_for(&p.name).map(|r| r.enc == Enc::Binary).unwrap_or(false);
        if (binary_rule || !looks_text(&p.data)) && !looks_utf16(&p.data) && !looks_text(&p.data) {
            return format!("{} bytes binários\n{}", p.data.len(), hex_head(&p.data, 96));
        }
        let t = decode_text(&p.data, rule_for(&p.name).map(|r| r.enc).unwrap_or(Enc::Utf8));
        let t = t.trim_start_matches('\u{feff}');
        match serde_json::from_str::<Value>(t) {
            Ok(v) => pretty_nested(&v),
            Err(_) => t.to_string(),
        }
    }
}

/// Signature at the start of an XPress9-compressed ABF, as UTF-16 (msmdsrv.exe .rdata
/// 0x102e63750, written by CompressUsingXPress9 sub_10067bb50).
pub const ABF_XPRESS9_SIGNATURE: &str = "This backup was created using XPress9 compression.";
/// Bytes skipped before the first block (msmdsrv FUN_100681260: size - 0x66).
pub const ABF_HEADER_BYTES: usize = 0x66;
/// Largest uncompressed block (decompressed page buffer 0x200000 in FUN_100681260).
pub const ABF_MAX_ORIG_BLOCK: u32 = 0x20_0000;
/// Largest compressed block (compressed page buffer 0x400000 in FUN_100681260).
pub const ABF_MAX_COMPR_BLOCK: u32 = 0x40_0000;

/// What the block walk of an XPress9 ABF found.
#[derive(Debug, Clone, PartialEq)]
pub struct AbfInfo {
    pub blocks: usize,
    pub compressed: u64,
    pub original: u64,
    pub error: Option<String>,
}

/// Walks the XPress9 ABF the way PCASTDDLRootImageLoad::ReadDecompressWritePage
/// (msmdsrv FUN_100714750) reads it: an 8-byte header {uiOrigSize, uiComprSize} (u32 LE),
/// then uiComprSize bytes. Each header must satisfy comprSize > 0, comprSize <= 4 MB and
/// origSize <= 2 MB. Blocks are not decompressed (the XPress9 decoder itself is not rebuilt).
pub fn abf_blocks(data: &[u8]) -> Option<AbfInfo> {
    let sig: Vec<u8> = ABF_XPRESS9_SIGNATURE.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    if data.len() < ABF_HEADER_BYTES || !data.starts_with(&sig) {
        return None;
    }
    let mut info = AbfInfo { blocks: 0, compressed: 0, original: 0, error: None };
    let mut pos = ABF_HEADER_BYTES;
    while pos < data.len() {
        if pos + 8 > data.len() {
            info.error = Some(format!("cabeçalho de bloco cortado no byte {pos}"));
            break;
        }
        let orig = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap());
        let compr = u32::from_le_bytes(data[pos + 4..pos + 8].try_into().unwrap());
        if compr == 0 || compr > ABF_MAX_COMPR_BLOCK || orig > ABF_MAX_ORIG_BLOCK {
            info.error = Some(format!("bloco {} inválido (original {orig}, comprimido {compr}): comprInfo.uiComprSize > 0 && <= 4 MB && uiOrigSize <= 2 MB", info.blocks + 1));
            break;
        }
        pos += 8;
        if pos + compr as usize > data.len() {
            info.error = Some(format!("bloco {} passa do fim do arquivo", info.blocks + 1));
            break;
        }
        pos += compr as usize;
        info.blocks += 1;
        info.compressed += compr as u64;
        info.original += orig as u64;
    }
    Some(info)
}

fn looks_text(b: &[u8]) -> bool {
    !b.is_empty() && b.iter().take(512).all(|&c| c >= 9 && c != 0x7F)
}
fn hex_head(b: &[u8], n: usize) -> String {
    b.iter().take(n).map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" ")
}

/// Pretty JSON where string fields that hold JSON (visualContainer.config, filters, query,
/// dataTransforms) are expanded too.
pub fn pretty_nested(v: &Value) -> String {
    fn expand(v: &Value) -> Value {
        match v {
            Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), expand(x))).collect()),
            Value::Array(a) => Value::Array(a.iter().map(expand).collect()),
            Value::String(s) if (s.starts_with('{') && s.ends_with('}')) || (s.starts_with('[') && s.ends_with(']')) => serde_json::from_str::<Value>(s).map(|x| expand(&x)).unwrap_or_else(|_| v.clone()),
            _ => v.clone(),
        }
    }
    serde_json::to_string_pretty(&expand(v)).unwrap_or_default()
}

// ---------------------------------------------------------------- DataMashup (MS-QDEFF)

/// DataMashup: u32 version (0), u32 length + package parts (a ZIP with Formulas/Section1.m,
/// Config/Package.xml, [Content_Types].xml), then permissions, metadata and permission bindings,
/// each length-prefixed (published format MS-QDEFF).
pub fn mashup_formulas(b: &[u8]) -> Result<String, String> {
    let version = u32le(b, 0)?;
    if version != 0 {
        return Err(format!("versão {version} do DataMashup desconhecida"));
    }
    let len = u32le(b, 4)? as usize;
    let pkg = b.get(8..8 + len).ok_or("pacote de consultas truncado")?;
    let entries = zip_read(pkg)?;
    let mut out = String::new();
    for e in &entries {
        if e.name.to_lowercase().ends_with(".m") {
            out.push_str(&format!("// {}\n{}\n", e.name, decode_text(&e.data, Enc::Utf8).trim_start_matches('\u{feff}')));
        }
    }
    let mut p = 8 + len;
    for label in ["Permissões", "Metadados"] {
        if let Ok(n) = u32le(b, p) {
            let n = n as usize;
            if let Some(s) = b.get(p + 4..p + 4 + n) {
                if label == "Permissões" && n > 0 {
                    out.push_str(&format!("\n// {label} ({n} bytes)\n{}\n", decode_text(s, Enc::Utf8).trim_start_matches('\u{feff}')));
                } else if n > 0 {
                    out.push_str(&format!("\n// {label}: {n} bytes\n"));
                }
            }
            p += 4 + n;
        }
    }
    if out.is_empty() {
        out = format!("Pacote de consultas com {} entradas, sem fórmulas M.", entries.len());
    }
    Ok(out)
}

/// Query names from `shared Name = ...;` lines of Section1.m.
pub fn m_query_names(m: &str) -> Vec<String> {
    m.lines()
        .filter_map(|l| l.trim().strip_prefix("shared "))
        .filter_map(|r| r.split_once('=').map(|(n, _)| n.trim().trim_start_matches("#\"").trim_end_matches('"').to_string()))
        .collect()
}

// ---------------------------------------------------------------- validation

/// PowerBIPackager.Validate + IsPackageCorruptedByMalwareDetection, on the parts that were read.
pub fn validate(parts: &[Part]) -> (Option<String>, Vec<String>) {
    let mut problems = vec![];
    let has = |n: &str| parts.iter().any(|p| p.name.eq_ignore_ascii_case(n));
    for r in PART_RULES {
        if has(&format!("{}.txt", r.path)) {
            problems.push(format!("Arquivo danificado por um antivírus: existe {}.txt (KnownCorruption).", r.path));
        }
    }
    let version = parts.iter().find(|p| p.name.eq_ignore_ascii_case("/Version")).map(|p| decode_text(&p.data, Enc::Utf16).trim_matches(char::from(0)).trim().to_string());
    match &version {
        None => problems.push("Falta a parte obrigatória /Version (A required package part is missing).".into()),
        Some(v) => {
            if let Err(e) = validate_version(v) {
                problems.push(e)
            }
        }
    }
    if has("/DataModel") && has("/DataModelSchema") {
        problems.push("Package cannot contain both a DataModel and DataModelSchema part.".into());
    }
    let definition = parts.iter().any(|p| p.name.to_lowercase().starts_with("/report/definition/"));
    if has("/Report/Layout") && definition {
        problems.push("Package cannot contain both a Layout and Report/definition parts.".into());
    }
    if let Some(c) = parts.iter().find(|p| p.name.eq_ignore_ascii_case("/docProps/custom.xml")) {
        if c.data.len() > MAX_CUSTOM_PROPERTIES {
            problems.push("Custom properties in package cannot be larger than 2 MB".into());
        }
    }
    (version, problems)
}

// ---------------------------------------------------------------- reading

pub fn open(path: &Path) -> Result<Doc, String> {
    let kind = file_kind(path);
    let mut doc = Doc::new(path, kind);
    match kind {
        FileKind::Pbids => {
            let t = decode_text(&std::fs::read(path).map_err(|e| e.to_string())?, Enc::Utf8);
            let v: Value = serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| format!(".pbids inválido: {e}"))?;
            doc.version = v.get("version").and_then(|s| s.as_str()).map(String::from);
            doc.parts.push(Part { name: path.file_name().unwrap_or_default().to_string_lossy().into(), data: t.into_bytes(), deflated: false, compressed_size: 0 });
            for c in v.get("connections").and_then(|c| c.as_array()).into_iter().flatten() {
                let proto = c.pointer("/details/protocol").and_then(|s| s.as_str()).unwrap_or("?");
                let addr = c.pointer("/details/address").map(|a| a.to_string()).unwrap_or_default();
                let mode = c.get("mode").and_then(|s| s.as_str()).unwrap_or("(perguntar)");
                doc.notes.push(format!("Conexão {proto} {addr} · modo {mode}"));
            }
            doc.notes.push("ImportDataSourceFile: o Power BI abre um relatório novo e mostra o navegador dessa fonte.".into());
            doc.pbids = Some(v);
            return Ok(doc);
        }
        FileKind::Pbip | FileKind::Pbir => {
            read_project(path, &mut doc)?;
            return Ok(doc);
        }
        _ => {}
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if bytes.len() >= 8 && bytes[..8] == [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1] {
        return Err("O arquivo está protegido por rótulo de confidencialidade (contêiner criptografado). O Power BI pede login para descriptografar; o Open BI não abre esse arquivo.".into());
    }
    let entries = zip_read(&bytes)?;
    for e in entries {
        let name = format!("/{}", e.name.trim_start_matches('/'));
        if name == "/[Content_Types].xml" {
            doc.content_types = Some(String::from_utf8_lossy(&e.data).into_owned());
        }
        doc.parts.push(Part { name, data: e.data, deflated: e.deflated, compressed_size: e.compressed_size });
    }
    match kind {
        FileKind::Xlsx => {
            let power_pivot = doc.parts.iter().any(|p| p.name.to_lowercase().ends_with(".data"));
            doc.notes.push(if power_pivot {
                "Tem modelo Power Pivot (parte .data): o Power BI importa consultas, modelo e relatórios.".into()
            } else {
                "Sem parte .data: não há modelo Power Pivot para importar (ExcelImporter procura uma parte terminada em .data).".into()
            });
            return Ok(doc);
        }
        FileKind::Diagnostics => {
            doc.notes.push(format!("Pacote de diagnóstico com {} arquivos.", doc.parts.len()));
            return Ok(doc);
        }
        _ => {}
    }
    let (version, problems) = validate(&doc.parts);
    doc.version = version;
    doc.problems = problems;
    if let Some(v) = doc.version.as_deref().and_then(parse_version) {
        if v < V3_MODELS_VERSION {
            doc.notes.push("Formato anterior a 1.19: Settings e Metadata são binários e o Power BI converte para JSON ao salvar (EnsureCompatiblePackageFormat).".into());
        }
    }
    if kind == FileKind::Pbit && doc.part("/DataModel").is_some() {
        doc.notes.push("Este .pbit traz DataModel: um modelo normal leva só DataModelSchema.".into());
    }
    if doc.part("/SecurityBindings").is_some() {
        doc.notes.push("SecurityBindings presente: é protegido por DPAPI da conta que salvou; ao salvar pelo Open BI essa parte sai, como o Power BI faz quando não há criptografador.".into());
    }
    // report: GetReportDocumentContent order is Document, Exploration, Layout; PBIR lives in Report/definition
    if let Some(t) = doc.text("/Report/Layout") {
        let v: Value = serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| format!("Report/Layout inválido: {e}"))?;
        doc.pages = layout_pages(&v);
        doc.layout = Some(v);
    } else if doc.parts.iter().any(|p| p.name.to_lowercase().starts_with("/report/definition/")) {
        let files: BTreeMap<String, String> = doc
            .parts
            .iter()
            .filter(|p| p.name.to_lowercase().starts_with("/report/definition/"))
            .map(|p| (p.name["/Report/definition/".len()..].to_string(), decode_text(&p.data, Enc::Utf8)))
            .collect();
        doc.pages = pbir_pages(&files);
    } else if doc.part("/Report/Document").is_some() {
        doc.notes.push("Relatório no formato antigo Report/Document: o Power BI converte para Layout ao abrir (requiresConversionToReportLayout); o Open BI não lê esse formato.".into());
    }
    // model
    if let Some(t) = doc.text("/DataModelSchema") {
        let v: Value = serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| format!("DataModelSchema inválido: {e}"))?;
        read_model(&v, &mut doc);
        doc.model = Some(v);
    } else if doc.part("/DataModel").is_some() {
        model_from_layout(&mut doc);
        doc.notes.push("Modelo e dados estão no DataModel (XPress9): as tabelas mostradas vêm dos campos que os visuais usam.".into());
        if let Some(a) = doc.part("/DataModel").and_then(|p| abf_blocks(&p.data)) {
            doc.notes.push(format!("DataModel: {} blocos XPress9, banco ABF de {:.1} MB.", a.blocks, a.original as f64 / 1048576.0));
            if let Some(e) = a.error {
                doc.problems.push(format!("DataModel danificado: {e}"));
            }
        }
    }
    if let Some(p) = doc.part("/DataMashup") {
        if let Ok(m) = mashup_formulas(&p.data) {
            doc.queries = m_query_names(&m);
            doc.m_code = Some(m);
        }
    }
    Ok(doc)
}

fn read_project(path: &Path, doc: &mut Doc) -> Result<(), String> {
    let dir = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    let mut report_dir: Option<PathBuf> = None;
    let mut model_dir: Option<PathBuf> = None;
    if doc.kind == FileKind::Pbip {
        let t = decode_text(&std::fs::read(path).map_err(|e| e.to_string())?, Enc::Utf8);
        let v: Value = serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| format!(".pbip inválido: {e}"))?;
        doc.version = v.get("version").and_then(|s| s.as_str()).map(|s| s.to_string());
        for a in v.get("artifacts").and_then(|a| a.as_array()).into_iter().flatten() {
            if let Some(p) = a.pointer("/report/path").and_then(|s| s.as_str()) {
                report_dir = Some(dir.join(p));
            }
        }
        doc.parts.push(Part { name: path.file_name().unwrap_or_default().to_string_lossy().into(), data: t.into_bytes(), deflated: false, compressed_size: 0 });
    } else {
        report_dir = Some(dir.clone());
    }
    let rd = report_dir.ok_or("o .pbip não aponta para um relatório (artifacts[].report.path)")?;
    if let Ok(t) = std::fs::read(rd.join("definition.pbir")) {
        let t = decode_text(&t, Enc::Utf8);
        if let Ok(v) = serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')) {
            if let Some(p) = v.pointer("/datasetReference/byPath/path").and_then(|s| s.as_str()) {
                model_dir = Some(rd.join(p));
            }
            if v.pointer("/datasetReference/byConnection").is_some() {
                doc.notes.push("O relatório usa um modelo publicado (byConnection): conexão ao vivo.".into());
            }
        }
    }
    collect_folder(&dir, &rd, doc);
    if let Some(t) = std::fs::read(rd.join("report.json")).ok().map(|b| decode_text(&b, Enc::Utf8)) {
        if let Ok(v) = serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')) {
            if v.get("sections").is_some() {
                doc.pages = layout_pages(&v);
                doc.layout = Some(v);
            }
        }
    }
    if doc.pages.is_empty() && rd.join("definition").is_dir() {
        let mut files = BTreeMap::new();
        let base = rd.join("definition");
        walk(&base, &mut |p| {
            if let (Ok(rel), Ok(b)) = (p.strip_prefix(&base), std::fs::read(p)) {
                files.insert(rel.to_string_lossy().replace('\\', "/"), decode_text(&b, Enc::Utf8));
            }
        });
        doc.pages = pbir_pages(&files);
    }
    if let Some(md) = model_dir {
        collect_folder(&dir, &md, doc);
        if let Some(t) = std::fs::read(md.join("model.bim")).ok().map(|b| decode_text(&b, Enc::Utf8)) {
            if let Ok(v) = serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')) {
                read_model(&v, doc);
                doc.model = Some(v);
            }
        } else if md.join("definition").is_dir() {
            let mut tmdl = String::new();
            walk(&md.join("definition"), &mut |p| {
                if p.extension().map(|e| e == "tmdl").unwrap_or(false) {
                    if let Ok(b) = std::fs::read(p) {
                        tmdl.push_str(&decode_text(&b, Enc::Utf8));
                        tmdl.push('\n');
                    }
                }
            });
            read_tmdl(&tmdl, doc);
        }
    } else {
        model_from_layout(doc);
    }
    Ok(())
}

fn walk(dir: &Path, f: &mut dyn FnMut(&Path)) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut items: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    items.sort();
    for p in items {
        if p.is_dir() {
            walk(&p, f);
        } else {
            f(&p);
        }
    }
}

fn collect_folder(root: &Path, dir: &Path, doc: &mut Doc) {
    walk(dir, &mut |p| {
        if let Ok(b) = std::fs::read(p) {
            let name = p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/");
            doc.parts.push(Part { name, compressed_size: 0, deflated: false, data: b });
        }
    });
}

/// sections[] → pages, ordered by `ordinal` when present; each visualContainer's `config`
/// (a JSON string in the file) is parsed.
pub fn layout_pages(v: &Value) -> Vec<PageDoc> {
    let mut sections: Vec<&Value> = v.get("sections").and_then(|s| s.as_array()).map(|a| a.iter().collect()).unwrap_or_default();
    sections.sort_by_key(|s| s.get("ordinal").and_then(|o| o.as_i64()).unwrap_or(0));
    let mut out = vec![];
    for s in sections {
        let mut page = PageDoc {
            name: s.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            display_name: s.get("displayName").and_then(|x| x.as_str()).unwrap_or("Página").to_string(),
            width: s.get("width").and_then(|x| x.as_f64()).unwrap_or(1280.0) as f32,
            height: s.get("height").and_then(|x| x.as_f64()).unwrap_or(720.0) as f32,
            visuals: vec![],
        };
        for vc in s.get("visualContainers").and_then(|x| x.as_array()).into_iter().flatten() {
            let mut vc = vc.clone();
            if let Some(cfg) = vc.get("config").and_then(|c| c.as_str()).and_then(|c| serde_json::from_str::<Value>(c).ok()) {
                vc["config"] = cfg;
            }
            page.visuals.push(vc);
        }
        out.push(page);
    }
    out
}

fn pbir_field_ref(field: &Value) -> Option<String> {
    for (k, sum) in [("Column", false), ("Measure", false), ("Aggregation", true)] {
        if let Some(x) = field.get(k) {
            let inner = if sum { x.pointer("/Expression/Column")? } else { x };
            let t = inner.pointer("/Expression/SourceRef/Entity").or_else(|| inner.pointer("/Expression/SourceRef/Source"))?.as_str()?;
            let p = inner.get("Property")?.as_str()?;
            return Some(if sum { format!("Sum({t}.{p})") } else { format!("{t}.{p}") });
        }
    }
    None
}

/// PBIR (Report/definition or <name>.Report/definition): pages/pages.json pageOrder,
/// pages/<id>/page.json, pages/<id>/visuals/<id>/visual.json → the same container shape as Layout.
pub fn pbir_pages(files: &BTreeMap<String, String>) -> Vec<PageDoc> {
    let parse = |t: &String| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok();
    let order: Vec<String> = files
        .get("pages/pages.json")
        .and_then(parse)
        .and_then(|v| v.get("pageOrder").and_then(|o| o.as_array()).map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()))
        .unwrap_or_default();
    let mut ids: Vec<String> = files.keys().filter_map(|k| k.strip_prefix("pages/").and_then(|r| r.strip_suffix("/page.json")).map(String::from)).collect();
    ids.sort_by_key(|id| order.iter().position(|o| o == id).unwrap_or(usize::MAX));
    let mut out = vec![];
    for id in ids {
        let Some(pv) = files.get(&format!("pages/{id}/page.json")).and_then(parse) else { continue };
        let mut page = PageDoc {
            name: pv.get("name").and_then(|x| x.as_str()).unwrap_or(&id).to_string(),
            display_name: pv.get("displayName").and_then(|x| x.as_str()).unwrap_or(&id).to_string(),
            width: pv.get("width").and_then(|x| x.as_f64()).unwrap_or(1280.0) as f32,
            height: pv.get("height").and_then(|x| x.as_f64()).unwrap_or(720.0) as f32,
            visuals: vec![],
        };
        let prefix = format!("pages/{id}/visuals/");
        for (k, t) in files.iter().filter(|(k, _)| k.starts_with(&prefix) && k.ends_with("/visual.json")) {
            let Some(v) = parse(t) else { continue };
            let pos = v.get("position").cloned().unwrap_or(json!({}));
            let mut projections = serde_json::Map::new();
            if let Some(qs) = v.pointer("/visual/query/queryState").and_then(|q| q.as_object()) {
                for (role, r) in qs {
                    let list: Vec<Value> = r
                        .get("projections")
                        .and_then(|p| p.as_array())
                        .into_iter()
                        .flatten()
                        .filter_map(|p| p.get("queryRef").and_then(|q| q.as_str()).map(String::from).or_else(|| p.get("field").and_then(pbir_field_ref)))
                        .map(|q| json!({ "queryRef": q }))
                        .collect();
                    projections.insert(role.clone(), Value::Array(list));
                }
            }
            let name = v.get("name").and_then(|x| x.as_str()).map(String::from).unwrap_or_else(|| k[prefix.len()..].split('/').next().unwrap_or("visual").to_string());
            let visual_type = if v.get("visualGroup").is_some() { json!("group") } else { v.pointer("/visual/visualType").cloned().unwrap_or(json!("unknown")) };
            let single = json!({
                "visualType": visual_type,
                "projections": projections,
                "objects": v.pointer("/visual/objects").cloned().unwrap_or(json!({}))
            });
            page.visuals.push(json!({
                "x": pos.get("x"), "y": pos.get("y"), "z": pos.get("z"), "width": pos.get("width"), "height": pos.get("height"),
                "config": { "name": name, "layouts": [{ "id": 0, "position": pos }], "singleVisual": single }
            }));
        }
        out.push(page);
    }
    out
}

/// DataModelSchema / model.bim (TOM JSON): model.tables[].columns / measures, model.relationships.
pub fn read_model(v: &Value, doc: &mut Doc) {
    let m = v.get("model").unwrap_or(v);
    doc.tables.clear();
    for t in m.get("tables").and_then(|t| t.as_array()).into_iter().flatten() {
        let mut mt = ModelTable {
            name: t.get("name").and_then(|s| s.as_str()).unwrap_or_default().to_string(),
            hidden: t.get("isHidden").and_then(|b| b.as_bool()).unwrap_or(false) || t.get("showAsVariationsOnly").and_then(|b| b.as_bool()).unwrap_or(false),
            ..Default::default()
        };
        for c in t.get("columns").and_then(|c| c.as_array()).into_iter().flatten() {
            if c.get("type").and_then(|s| s.as_str()) == Some("rowNumber") {
                continue;
            }
            mt.columns.push((
                c.get("name").and_then(|s| s.as_str()).unwrap_or_default().to_string(),
                c.get("dataType").and_then(|s| s.as_str()).unwrap_or("string").to_string(),
                c.get("type").and_then(|s| s.as_str()) == Some("calculated"),
            ));
        }
        for ms in t.get("measures").and_then(|c| c.as_array()).into_iter().flatten() {
            let expr = match ms.get("expression") {
                Some(Value::Array(a)) => a.iter().filter_map(|l| l.as_str()).collect::<Vec<_>>().join("\n"),
                Some(Value::String(s)) => s.clone(),
                _ => String::new(),
            };
            mt.measures.push((ms.get("name").and_then(|s| s.as_str()).unwrap_or_default().to_string(), expr));
        }
        doc.tables.push(mt);
    }
    // since the queries moved into the model, M lives in partitions (source.type "m") and
    // model.expressions (shared queries and parameters)
    let lines = |v: Option<&Value>| match v {
        Some(Value::Array(a)) => a.iter().filter_map(|l| l.as_str()).collect::<Vec<_>>().join("\n"),
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    };
    let mut m_code = String::new();
    let mut queries = vec![];
    for t in m.get("tables").and_then(|t| t.as_array()).into_iter().flatten() {
        for p in t.get("partitions").and_then(|p| p.as_array()).into_iter().flatten() {
            if p.pointer("/source/type").and_then(|s| s.as_str()) == Some("m") {
                let name = t.get("name").and_then(|s| s.as_str()).unwrap_or_default().to_string();
                m_code.push_str(&format!("shared #\"{}\" = {};\n\n", name, lines(p.pointer("/source/expression"))));
                queries.push(name);
            }
        }
    }
    for e in m.get("expressions").and_then(|e| e.as_array()).into_iter().flatten() {
        let name = e.get("name").and_then(|s| s.as_str()).unwrap_or_default().to_string();
        m_code.push_str(&format!("shared #\"{}\" = {};\n\n", name, lines(e.get("expression"))));
        queries.push(name);
    }
    if !queries.is_empty() && doc.m_code.is_none() {
        doc.m_code = Some(format!("// consultas M guardadas no modelo (partitions e expressions)\nsection Section1;\n\n{m_code}"));
        doc.queries = queries;
    }
    doc.relationships = m
        .get("relationships")
        .and_then(|r| r.as_array())
        .into_iter()
        .flatten()
        .map(|r| {
            let s = |k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_string();
            (format!("{}[{}]", s("fromTable"), s("fromColumn")), format!("{}[{}]", s("toTable"), s("toColumn")))
        })
        .collect();
}

/// TMDL: `table X`, `column Y`, `measure Z = ...`, `dataType: t`, `relationship` blocks.
pub fn read_tmdl(text: &str, doc: &mut Doc) {
    let mut cur: Option<ModelTable> = None;
    let mut last_col: Option<usize> = None;
    let mut rel: Option<(String, String)> = None;
    let unq = |s: &str| s.trim().trim_matches('\'').to_string();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent == 0 {
            if let Some(tb) = cur.take() {
                doc.tables.push(tb);
            }
            if let Some(r) = rel.take() {
                doc.relationships.push(r);
            }
            last_col = None;
            if let Some(n) = t.strip_prefix("table ") {
                cur = Some(ModelTable { name: unq(n), ..Default::default() });
            } else if t.starts_with("relationship ") {
                rel = Some((String::new(), String::new()));
            }
            continue;
        }
        if let Some(tb) = cur.as_mut() {
            if let Some(n) = t.strip_prefix("column ") {
                let (name, calc) = match n.split_once('=') {
                    Some((a, _)) => (unq(a), true),
                    None => (unq(n), false),
                };
                tb.columns.push((name, "string".into(), calc));
                last_col = Some(tb.columns.len() - 1);
            } else if let Some(n) = t.strip_prefix("measure ") {
                let (name, expr) = n.split_once('=').map(|(a, b)| (unq(a), b.trim().to_string())).unwrap_or((unq(n), String::new()));
                tb.measures.push((name, expr));
                last_col = None;
            } else if let (Some(d), Some(i)) = (t.strip_prefix("dataType:"), last_col) {
                tb.columns[i].1 = d.trim().to_string();
            } else if t == "isHidden" && last_col.is_none() {
                tb.hidden = true;
            }
        } else if let Some(r) = rel.as_mut() {
            if let Some(x) = t.strip_prefix("fromColumn:") {
                r.0 = tmdl_ref(x);
            } else if let Some(x) = t.strip_prefix("toColumn:") {
                r.1 = tmdl_ref(x);
            }
        }
    }
    if let Some(tb) = cur.take() {
        doc.tables.push(tb);
    }
    if let Some(r) = rel.take() {
        doc.relationships.push(r);
    }
}

fn tmdl_ref(x: &str) -> String {
    let x = x.trim();
    match x.rsplit_once('.') {
        Some((t, c)) => format!("{}[{}]", t.trim_matches('\''), c.trim_matches('\'')),
        None => x.to_string(),
    }
}

/// With only the XPress9 DataModel, rebuild tables from what the visuals query
/// (prototypeQuery From/Select).
pub fn model_from_layout(doc: &mut Doc) {
    let mut tables: BTreeMap<String, ModelTable> = BTreeMap::new();
    for p in &doc.pages {
        for vc in &p.visuals {
            let single = vc.pointer("/config/singleVisual");
            let entity_of: BTreeMap<String, String> = single
                .and_then(|s| s.pointer("/prototypeQuery/From"))
                .and_then(|f| f.as_array())
                .into_iter()
                .flatten()
                .filter_map(|f| Some((f.get("Name")?.as_str()?.to_string(), f.get("Entity")?.as_str()?.to_string())))
                .collect();
            for sel in single.and_then(|s| s.pointer("/prototypeQuery/Select")).and_then(|s| s.as_array()).into_iter().flatten() {
                let (node, measure, sum) = if let Some(m) = sel.get("Measure") {
                    (m, true, false)
                } else if let Some(c) = sel.get("Column") {
                    (c, false, false)
                } else if let Some(a) = sel.pointer("/Aggregation/Expression/Column") {
                    (a, false, true)
                } else {
                    continue;
                };
                let Some(src) = node.pointer("/Expression/SourceRef/Source").and_then(|s| s.as_str()) else { continue };
                let Some(prop) = node.get("Property").and_then(|s| s.as_str()) else { continue };
                let entity = entity_of.get(src).cloned().unwrap_or_else(|| src.to_string());
                let t = tables.entry(entity.clone()).or_insert_with(|| ModelTable { name: entity, ..Default::default() });
                if measure {
                    if !t.measures.iter().any(|m| m.0 == prop) {
                        t.measures.push((prop.to_string(), String::new()));
                    }
                } else if !t.columns.iter().any(|c| c.0 == prop) {
                    t.columns.push((prop.to_string(), if sum { "double".into() } else { "string".into() }, false));
                }
            }
        }
    }
    doc.tables = tables.into_values().collect();
}

// ---------------------------------------------------------------- writing

/// Builds TOM JSON (DataModelSchema) for a template when the source had no schema.
pub fn schema_from_tables(tables: &[ModelTable], relationships: &[(String, String)]) -> Value {
    let split = |r: &str| -> (String, String) {
        match r.split_once('[') {
            Some((t, c)) => (t.to_string(), c.trim_end_matches(']').to_string()),
            None => (r.to_string(), String::new()),
        }
    };
    json!({
        "name": "SemanticModel",
        "compatibilityLevel": 1550,
        "model": {
            "culture": "pt-BR",
            "defaultPowerBIDataSourceVersion": "powerBI_V3",
            "tables": tables.iter().map(|t| json!({
                "name": t.name,
                "columns": t.columns.iter().map(|c| {
                    let mut o = json!({ "name": c.0, "dataType": c.1, "sourceColumn": c.0 });
                    if c.2 { o["type"] = json!("calculated"); }
                    o
                }).collect::<Vec<_>>(),
                "measures": t.measures.iter().map(|m| json!({ "name": m.0, "expression": m.1 })).collect::<Vec<_>>()
            })).collect::<Vec<_>>(),
            "relationships": relationships.iter().enumerate().map(|(i, (a, b))| {
                let (ft, fc) = split(a);
                let (tt, tc) = split(b);
                json!({ "name": format!("rel{i}"), "fromTable": ft, "fromColumn": fc, "toTable": tt, "toColumn": tc })
            }).collect::<Vec<_>>()
        }
    })
}

/// Order of PowerBIPackager.Save: Version first, then Mashup/UnappliedChanges, DataModelSchema,
/// DataModel, DiagramLayout, Layout, Settings, Metadata, LinguisticSchema, DiagramState,
/// Connections, CustomVisuals, StaticResources, custom.xml, MobileState, DAXQueries,
/// Report/definition, TMDLScripts, Copilot, VerifiedAnswers, SecurityBindings.
fn save_rank(name: &str) -> usize {
    const ORDER: &[&str] = &["/Version", "/DataMashup", "/UnappliedChanges", "/DataModelSchema", "/DataModel", "/DiagramLayout", "/Report/Layout", "/Settings", "/Metadata", "/Report/LinguisticSchema", "/DiagramState", "/Connections", "/Report/CustomVisuals", "/Report/StaticResources", "/docProps/custom.xml", "/Report/MobileState", "/DAXQueries", "/Report/definition", "/TMDLScripts", "/Copilot", "/VerifiedAnswers", "/SecurityBindings"];
    let l = name.to_lowercase();
    ORDER.iter().position(|o| l == o.to_lowercase() || l.starts_with(&format!("{}/", o.to_lowercase()))).unwrap_or(ORDER.len())
}

/// [Content_Types].xml: defaults of the original are kept; every part gets an Override with the
/// original type, "application/json" for Settings/Metadata (ReportSettingsUtils/ReportMetadataUtils)
/// and "" otherwise (StreamablePowerBIPackagePartContent's default content type).
pub fn content_types(original: Option<&str>, parts: &[String]) -> String {
    let mut defaults: Vec<(String, String)> = vec![];
    let mut overrides: BTreeMap<String, String> = BTreeMap::new();
    if let Some(o) = original {
        for tag in o.split('<').filter(|t| t.starts_with("Default ") || t.starts_with("Override ")) {
            let attr = |k: &str| tag.split(&format!("{k}=\"")).nth(1).and_then(|r| r.split('"').next()).map(xml_unescape);
            if tag.starts_with("Default ") {
                if let (Some(e), Some(c)) = (attr("Extension"), attr("ContentType")) {
                    defaults.push((e, c));
                }
            } else if let (Some(p), Some(c)) = (attr("PartName"), attr("ContentType")) {
                overrides.insert(p.to_lowercase(), c);
            }
        }
    }
    if !defaults.iter().any(|(e, _)| e.eq_ignore_ascii_case("json")) {
        defaults.push(("json".into(), String::new()));
    }
    let mut s = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">");
    for (e, c) in &defaults {
        s.push_str(&format!("<Default Extension=\"{}\" ContentType=\"{}\" />", xml_escape(e), xml_escape(c)));
    }
    for p in parts {
        let ext = p.rsplit('/').next().and_then(|f| f.rsplit_once('.')).map(|(_, e)| e.to_lowercase());
        let ct = overrides.get(&p.to_lowercase()).cloned().unwrap_or_else(|| if p.eq_ignore_ascii_case("/Settings") || p.eq_ignore_ascii_case("/Metadata") { "application/json".into() } else { String::new() });
        if let Some(e) = ext {
            if defaults.iter().any(|(de, dc)| de.eq_ignore_ascii_case(&e) && *dc == ct) {
                continue;
            }
        }
        s.push_str(&format!("<Override PartName=\"{}\" ContentType=\"{}\" />", xml_escape(p), xml_escape(&ct)));
    }
    s.push_str("</Types>");
    s
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}
fn xml_unescape(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

/// Writes the parts as a .pbix (template=false) or .pbit (template=true: Save(includeData:false)
/// drops DataModel; the file must keep a DataModelSchema). SecurityBindings is dropped (no
/// encrypter), the old report parts are removed (RemoveUnusedParts) and the result is validated
/// again, like PowerBIPackager.Save → Validate(stream).
pub fn write_package(parts: &BTreeMap<String, Vec<u8>>, original_ct: Option<&str>, template: bool) -> Result<Vec<u8>, String> {
    let mut parts = parts.clone();
    parts.retain(|k, _| {
        let l = k.to_lowercase();
        l != "/[content_types].xml" && l != "/securitybindings" && l != "/report/document" && l != "/report/exploration" && l != "/report/pages" && !l.starts_with("/_rels/") && !l.starts_with("/package/")
    });
    if template {
        parts.retain(|k, _| !k.eq_ignore_ascii_case("/DataModel"));
        if !parts.keys().any(|k| k.eq_ignore_ascii_case("/DataModelSchema")) {
            return Err("Um modelo (.pbit) precisa do DataModelSchema.".into());
        }
    }
    if !parts.keys().any(|k| k.eq_ignore_ascii_case("/Version")) {
        parts.insert("/Version".into(), encode_utf16(CURRENT_VERSION));
    }
    let mut names: Vec<String> = parts.keys().cloned().collect();
    names.sort_by_key(|n| (save_rank(n), n.clone()));
    let ct = content_types(original_ct, &names);
    let mut entries: Vec<(String, Vec<u8>, bool)> = names.iter().map(|n| (n.trim_start_matches('/').to_string(), parts[n].clone(), !n.eq_ignore_ascii_case("/DataModel"))).collect();
    entries.push(("[Content_Types].xml".into(), ct.into_bytes(), true));
    let bytes = zip_write(&entries)?;
    let check: Vec<Part> = zip_read(&bytes)?.into_iter().map(|e| Part { name: format!("/{}", e.name), data: e.data, deflated: e.deflated, compressed_size: e.compressed_size }).collect();
    let (_, problems) = validate(&check);
    if let Some(p) = problems.first() {
        return Err(format!("O arquivo gravado não passou na validação: {p}"));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn sample_parts(with_model: bool) -> BTreeMap<String, Vec<u8>> {
        let layout = json!({
            "id": 0,
            "sections": [{
                "name": "ReportSection1", "displayName": "Vendas", "width": 1280, "height": 720, "ordinal": 0,
                "visualContainers": [{
                    "x": 10, "y": 20, "z": 0, "width": 400, "height": 300,
                    "config": serde_json::to_string(&json!({
                        "name": "abc123",
                        "layouts": [{ "id": 0, "position": { "x": 10, "y": 20, "z": 0, "width": 400, "height": 300 } }],
                        "singleVisual": {
                            "visualType": "clusteredColumnChart",
                            "projections": { "Category": [{ "queryRef": "Sales.Region" }], "Y": [{ "queryRef": "Sum(Sales.Amount)" }] },
                            "prototypeQuery": { "Version": 2, "From": [{ "Name": "s", "Entity": "Sales", "Type": 0 }],
                                "Select": [ { "Column": { "Expression": { "SourceRef": { "Source": "s" } }, "Property": "Region" }, "Name": "Sales.Region" },
                                            { "Aggregation": { "Expression": { "Column": { "Expression": { "SourceRef": { "Source": "s" } }, "Property": "Amount" } }, "Function": 0 }, "Name": "Sum(Sales.Amount)" } ] }
                        }
                    })).unwrap()
                }]
            }]
        });
        let mut p = BTreeMap::new();
        p.insert("/Version".to_string(), encode_utf16("1.28"));
        p.insert("/Report/Layout".to_string(), encode_utf16(&layout.to_string()));
        p.insert("/Connections".to_string(), br#"{"Version":1,"Connections":[]}"#.to_vec());
        if with_model {
            let schema = json!({ "name": "m", "compatibilityLevel": 1550, "model": { "tables": [{ "name": "Sales", "columns": [{ "name": "Region", "dataType": "string" }, { "name": "Amount", "dataType": "double" }], "measures": [{ "name": "Total", "expression": "SUM(Sales[Amount])" }] }] } });
            p.insert("/DataModelSchema".to_string(), encode_utf16(&schema.to_string()));
        } else {
            p.insert("/DataModel".to_string(), vec![0u8; 64]);
        }
        p
    }

    #[test]
    fn pbit_round_trip_reads_pages_visuals_and_model() {
        let bytes = write_package(&sample_parts(true), None, true).unwrap();
        let dir = std::env::temp_dir().join("openbi_pbix_test");
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("t.pbit");
        std::fs::write(&f, &bytes).unwrap();
        let d = open(&f).unwrap();
        assert_eq!(d.kind, FileKind::Pbit);
        assert!(d.problems.is_empty(), "{:?}", d.problems);
        assert_eq!(d.version.as_deref(), Some("1.28"));
        assert_eq!(d.pages.len(), 1);
        assert_eq!(d.pages[0].display_name, "Vendas");
        assert_eq!(d.pages[0].visuals[0].pointer("/config/singleVisual/visualType").and_then(|s| s.as_str()), Some("clusteredColumnChart"));
        assert_eq!(d.tables[0].name, "Sales");
        assert_eq!(d.tables[0].measures[0].0, "Total");
        assert!(d.content_types.as_deref().unwrap().contains("/Version"));
        assert!(d.text("/Connections").unwrap().starts_with("{\"Version\""));
    }

    #[test]
    fn pbix_with_data_model_gets_tables_from_the_report_and_template_needs_a_schema() {
        let bytes = write_package(&sample_parts(false), None, false).unwrap();
        let dir = std::env::temp_dir().join("openbi_pbix_test");
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("t.pbix");
        std::fs::write(&f, &bytes).unwrap();
        let d = open(&f).unwrap();
        assert!(d.problems.is_empty(), "{:?}", d.problems);
        let t = &d.tables[0];
        assert_eq!(t.name, "Sales");
        assert!(t.columns.iter().any(|c| c.0 == "Amount" && c.1 == "double"));
        assert!(!d.part("/DataModel").unwrap().deflated);
        assert!(d.part("/Report/Layout").unwrap().deflated);
        assert!(write_package(&sample_parts(false), None, true).is_err());
    }

    #[test]
    fn abf_block_walk_follows_msmdsrv() {
        let mut d: Vec<u8> = ABF_XPRESS9_SIGNATURE.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        assert_eq!(d.len(), 100); // 50 UTF-16 chars, then 2 bytes up to the 0x66 header
        d.resize(ABF_HEADER_BYTES, 0);
        for (orig, compr) in [(0x200000u32, 10u32), (500, 3)] {
            d.extend(orig.to_le_bytes());
            d.extend(compr.to_le_bytes());
            d.extend(vec![0u8; compr as usize]);
        }
        let a = abf_blocks(&d).unwrap();
        assert_eq!((a.blocks, a.original, a.compressed, a.error), (2, 0x200000 + 500, 13, None));
        let mut bad = d.clone();
        bad.extend(0x200001u32.to_le_bytes());
        bad.extend(1u32.to_le_bytes());
        bad.push(0);
        assert!(abf_blocks(&bad).unwrap().error.is_some());
        assert!(abf_blocks(b"not an abf").is_none());
    }

    #[test]
    fn validation_follows_power_bi_packager() {
        let mk = |n: &str, d: &[u8]| Part { name: n.into(), data: d.to_vec(), deflated: true, compressed_size: 0 };
        let (v, p) = validate(&[mk("/Version", &encode_utf16("1.36"))]);
        assert_eq!(v.as_deref(), Some("1.36"));
        assert!(p.is_empty());
        assert!(validate(&[mk("/Version", &encode_utf16("1.99"))]).1[0].contains("mais nova"));
        assert!(validate(&[mk("/Version", &encode_utf16("abc"))]).1[0].contains("not a valid"));
        assert!(validate(&[mk("/Report/Layout", b"x")]).1[0].contains("/Version"));
        let both = validate(&[mk("/Version", &encode_utf16("1.28")), mk("/DataModel", b"x"), mk("/DataModelSchema", b"x")]).1;
        assert!(both[0].contains("both a DataModel"));
        let virus = validate(&[mk("/Version", &encode_utf16("1.28")), mk("/DataModel.txt", b"x")]).1;
        assert!(virus[0].contains("antivírus"));
        assert_eq!(file_kind(Path::new("C:/x/~$a (Recuperado 1).pbix")), FileKind::AutoRecover);
        assert_eq!(file_kind(Path::new("a.PBIDS")), FileKind::Pbids);
        assert_eq!(file_kind(Path::new("a.pbip")), FileKind::Pbip);
    }

    #[test]
    fn mashup_and_tmdl_and_pbir() {
        let inner = zip_write(&[("Formulas/Section1.m".into(), b"section Section1;\r\nshared Sales = let a = 1 in a;\r\nshared #\"Data Atual\" = 2;".to_vec(), true)]).unwrap();
        let mut m = 0u32.to_le_bytes().to_vec();
        m.extend_from_slice(&(inner.len() as u32).to_le_bytes());
        m.extend_from_slice(&inner);
        m.extend_from_slice(&0u32.to_le_bytes());
        let code = mashup_formulas(&m).unwrap();
        assert_eq!(m_query_names(&code), vec!["Sales".to_string(), "Data Atual".to_string()]);
        let mut d = Doc::new(Path::new("x.pbip"), FileKind::Pbip);
        read_tmdl("table Sales\n\tmeasure Total = SUM(Sales[Amount])\n\tcolumn Amount\n\t\tdataType: double\n\nrelationship r1\n\tfromColumn: Sales.Region\n\ttoColumn: Regions.Region\n", &mut d);
        assert_eq!(d.tables[0].columns[0].1, "double");
        assert_eq!(d.relationships[0], ("Sales[Region]".to_string(), "Regions[Region]".to_string()));
        let mut files = BTreeMap::new();
        files.insert("pages/pages.json".to_string(), r#"{"pageOrder":["p2","p1"]}"#.to_string());
        files.insert("pages/p1/page.json".to_string(), r#"{"name":"p1","displayName":"Um","width":1280,"height":720}"#.to_string());
        files.insert("pages/p2/page.json".to_string(), r#"{"name":"p2","displayName":"Dois","width":1280,"height":720}"#.to_string());
        files.insert("pages/p2/visuals/v1/visual.json".to_string(), r#"{"name":"v1","position":{"x":1,"y":2,"z":0,"width":100,"height":50},"visual":{"visualType":"card","query":{"queryState":{"Values":{"projections":[{"field":{"Measure":{"Expression":{"SourceRef":{"Entity":"Sales"}},"Property":"Total"}},"queryRef":"Sales.Total"}]}}}}}"#.to_string());
        let pages = pbir_pages(&files);
        assert_eq!(pages[0].display_name, "Dois");
        assert_eq!(pages[0].visuals[0].pointer("/config/singleVisual/projections/Values/0/queryRef").and_then(|s| s.as_str()), Some("Sales.Total"));
    }
}
