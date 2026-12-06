// Excel workbooks for the chat (docs/chat.md → Fogli Excel; 6 Dec 2026,
// Edoardo: «rendere più potente easyisland», point 1). An .xlsx is a ZIP of
// XML like a .docx (ooxzip.rs, docx.rs `tags`): no new dependency.
//
// - Read: every sheet as a Markdown table with the column letters and the row
//   numbers, so the engine can name cells (B3); dates as dd/mm/yyyy, formulas
//   with their last value. Also for the engines, the memory and whole folders
//   (docx::text_of_file).
// - Create: sheets from rows of JSON values: numbers stay numbers, "=…" is a
//   formula, "gg/mm/aaaa" a date; the first row in bold and frozen.
// - Edit: cells set by address and rows appended, in a NEW file (never over the
//   original, as for Word): the cells' own styles stay, new rows take the style
//   of the row above, Excel recomputes the formulas when it opens the file
//   (calcPr fullCalcOnLoad; calcChain dropped). Macros of an .xlsm stay.
// Never: .xls of the old Excel, workbooks with a password (they are not ZIPs),
// overwriting the master cell of a shared formula (Excel would repair it).

use std::collections::{BTreeMap, HashMap};

use serde_json::Value;

use crate::docx::{attr, escape, tags, unescape, Kind, Tag};

/// Rows of a sheet given to the chat, at most (the rest: with range).
const MAX_ROWS: usize = 1000;
/// Columns given to the chat, at most.
const MAX_COLS: u32 = 60;
/// Characters of one cell in the text, at most.
const CELL_CHARS: usize = 200;
/// Cells written in one call, at most.
const MAX_CELLS: usize = 100_000;

// ---------------------------------------------------------------- addresses

/// "A" → 1, "AB" → 28.
pub fn col_number(letters: &str) -> Option<u32> {
    if letters.is_empty() || letters.len() > 3 {
        return None;
    }
    letters.chars().try_fold(0u32, |n, c| c.is_ascii_alphabetic().then(|| n * 26 + (c.to_ascii_uppercase() as u32 - 'A' as u32 + 1)))
}

/// 1 → "A", 28 → "AB".
pub fn col_letters(mut n: u32) -> String {
    let mut out = Vec::new();
    while n > 0 {
        let r = (n - 1) % 26;
        out.push((b'A' + r as u8) as char);
        n = (n - 1) / 26;
    }
    out.iter().rev().collect()
}

/// "B3" → (column 2, row 3); "$B$3" too.
pub fn cell_ref(r: &str) -> Option<(u32, u32)> {
    let r = r.trim().replace('$', "");
    let split = r.find(|c: char| c.is_ascii_digit())?;
    let col = col_number(r.get(..split)?)?;
    let row: u32 = r.get(split..)?.parse().ok()?;
    (row >= 1 && row <= 1_048_576 && col <= 16_384).then_some((col, row))
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

// ---------------------------------------------------------------- dates

/// Days since 1970-01-01 → (year, month, day).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}

/// (year, month, day) → days since 1970-01-01.
fn days_of(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Excel's serial (1900 system: 25569 = 1/1/1970) → "dd/mm/yyyy" (and "hh:mm").
fn date_text(serial: f64, base1904: bool) -> String {
    let serial = if base1904 { serial + 1462.0 } else { serial };
    let days = serial.floor() as i64 - 25_569;
    let (y, m, d) = civil(days);
    let secs = ((serial - serial.floor()) * 86_400.0).round() as i64;
    if secs == 0 {
        format!("{d:02}/{m:02}/{y}")
    } else if serial < 1.0 {
        format!("{:02}:{:02}", secs / 3600, secs % 3600 / 60)
    } else {
        format!("{d:02}/{m:02}/{y} {:02}:{:02}", secs / 3600, secs % 3600 / 60)
    }
}

/// "15/01/2027", "15/1/2027", "2027-01-15" → Excel's serial.
fn date_serial(s: &str) -> Option<f64> {
    let s = s.trim();
    let parts: Vec<&str> = s.split(['/', '-', '.']).collect();
    let [a, b, c] = parts.as_slice() else { return None };
    if !parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    let (y, m, d) = if a.len() == 4 && s.contains('-') { (a.parse().ok()?, b.parse().ok()?, c.parse().ok()?) } else if c.len() == 4 && !s.contains('-') { (c.parse().ok()?, b.parse().ok()?, a.parse().ok()?) } else { return None };
    let ok = (1..=12).contains(&m) && (1..=31).contains(&d) && (1900..=9999).contains(&y);
    let days = days_of(y, m, d);
    // Not a real day (31/02): not a date.
    (ok && civil(days) == (y, m, d)).then_some((days + 25_569) as f64)
}

// ---------------------------------------------------------------- the workbook

struct Book {
    entries: Vec<(String, Vec<u8>)>,
    /// (name, path of its XML in the ZIP)
    sheets: Vec<(String, String)>,
    strings: Vec<String>,
    /// cellXfs index → is a date format
    date_styles: Vec<bool>,
    base1904: bool,
}

fn entry<'a>(entries: &'a [(String, Vec<u8>)], name: &str) -> Option<&'a [u8]> {
    entries.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, b)| b.as_slice())
}

fn text_of(entries: &[(String, Vec<u8>)], name: &str) -> Option<String> {
    entry(entries, name).map(|b| String::from_utf8_lossy(b).into_owned())
}

/// The text between a tag and the next one.
fn inner(xml: &str, tags: &[Tag], i: usize) -> String {
    let start = tags.get(i).map(|t| t.end).unwrap_or(0);
    let end = tags.get(i + 1).map(|t| t.start).unwrap_or(start);
    unescape(xml.get(start..end).unwrap_or_default())
}

/// The text of the `<t>` in an `<si>` or `<is>` from tag `from` to its close,
/// without the phonetic runs (`rPh`).
fn rich_text(xml: &str, tags: &[Tag], from: usize, close: &str) -> (String, usize) {
    let mut out = String::new();
    let mut ph = 0;
    let mut j = from + 1;
    while let Some(t) = tags.get(j) {
        let n = local(t.name);
        match t.kind {
            Kind::Close if n == close => break,
            Kind::Open if n == "rPh" => ph += 1,
            Kind::Close if n == "rPh" => ph -= 1,
            Kind::Open if n == "t" && ph == 0 => out.push_str(&inner(xml, tags, j)),
            _ => {}
        }
        j += 1;
    }
    (out, j)
}

fn is_date_code(code: &str) -> bool {
    // Without the [colour] / [$-410] parts and the quoted text.
    let mut plain = String::new();
    let (mut quote, mut bracket) = (false, false);
    for c in code.chars() {
        match c {
            '"' => quote = !quote,
            '[' if !quote => bracket = true,
            ']' if !quote => bracket = false,
            c if !quote && !bracket => plain.push(c.to_ascii_lowercase()),
            _ => {}
        }
    }
    plain.contains('y') || plain.contains('d') || (plain.contains('h') && plain.contains('m'))
}

fn date_styles(styles: &str) -> Vec<bool> {
    let tags = tags(styles);
    let mut custom = HashMap::new();
    for t in &tags {
        if local(t.name) == "numFmt" {
            if let (Some(id), Some(code)) = (attr(t.raw, "numFmtId").and_then(|v| v.parse::<u32>().ok()), attr(t.raw, "formatCode")) {
                custom.insert(id, is_date_code(&unescape(code)));
            }
        }
    }
    let mut out = Vec::new();
    let mut in_xfs = false;
    for t in &tags {
        match (local(t.name), t.kind) {
            ("cellXfs", Kind::Open) => in_xfs = true,
            ("cellXfs", Kind::Close) => in_xfs = false,
            ("xf", Kind::Open | Kind::Empty) if in_xfs => {
                let id: u32 = attr(t.raw, "numFmtId").and_then(|v| v.parse().ok()).unwrap_or(0);
                out.push(custom.get(&id).copied().unwrap_or(matches!(id, 14..=22 | 45..=47)));
            }
            _ => {}
        }
    }
    out
}

fn open(bytes: &[u8]) -> Result<Book, String> {
    if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return Err("Questo file Excel non è un .xlsx aperto: è un .xls del vecchio Excel o è protetto da password. Va salvato come .xlsx senza password.".into());
    }
    let entries = crate::ooxzip::read(bytes)?;
    let wb = text_of(&entries, "xl/workbook.xml").ok_or("Non è una cartella di lavoro di Excel (manca xl/workbook.xml).")?;
    let rels = text_of(&entries, "xl/_rels/workbook.xml.rels").unwrap_or_default();
    let mut targets = HashMap::new();
    for t in tags(&rels) {
        if local(t.name) == "Relationship" {
            if let (Some(id), Some(target)) = (attr(t.raw, "Id"), attr(t.raw, "Target")) {
                let target = unescape(target);
                let path = match target.strip_prefix('/') {
                    Some(abs) => abs.to_string(),
                    None => format!("xl/{target}"),
                };
                targets.insert(id.to_string(), path);
            }
        }
    }
    let wb_tags = tags(&wb);
    let base1904 = wb_tags.iter().any(|t| local(t.name) == "workbookPr" && matches!(attr(t.raw, "date1904"), Some("1" | "true")));
    let mut sheets = Vec::new();
    for t in &wb_tags {
        if local(t.name) == "sheet" {
            let name = unescape(attr(t.raw, "name").unwrap_or_default());
            let rid = attr(t.raw, "r:id");
            if let Some(path) = rid.and_then(|r| targets.get(r)) {
                if entry(&entries, path).is_some() {
                    sheets.push((name, path.clone()));
                }
            }
        }
    }
    if sheets.is_empty() {
        return Err("Nella cartella di lavoro non ci sono fogli con celle (solo grafici?).".into());
    }
    let mut strings = Vec::new();
    if let Some(sst) = text_of(&entries, "xl/sharedStrings.xml") {
        let tg = tags(&sst);
        let mut i = 0;
        while let Some(t) = tg.get(i) {
            if local(t.name) == "si" {
                if t.kind == Kind::Empty {
                    strings.push(String::new());
                } else {
                    let (s, end) = rich_text(&sst, &tg, i, "si");
                    strings.push(s);
                    i = end;
                }
            }
            i += 1;
        }
    }
    let date_styles = text_of(&entries, "xl/styles.xml").map(|s| date_styles(&s)).unwrap_or_default();
    Ok(Book { entries, sheets, strings, date_styles, base1904 })
}

/// One cell as read: its value as text and its formula.
struct Read {
    text: String,
    formula: Option<String>,
}

fn number_text(v: &str) -> String {
    match v.trim().parse::<f64>() {
        Ok(n) if n.fract() == 0.0 && n.abs() < 1e15 => format!("{}", n as i64),
        Ok(n) => {
            let s = format!("{:.10}", n);
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        }
        Err(_) => v.trim().to_string(),
    }
}

/// The cells of a sheet: (row, column) → cell.
fn cells(book: &Book, xml: &str) -> BTreeMap<(u32, u32), Read> {
    let tg = tags(xml);
    let mut out = BTreeMap::new();
    let (mut row, mut col) = (0u32, 0u32);
    let mut i = 0;
    while let Some(t) = tg.get(i) {
        match (local(t.name), t.kind) {
            ("row", Kind::Open | Kind::Empty) => {
                row = attr(t.raw, "r").and_then(|v| v.parse().ok()).unwrap_or(row + 1);
                col = 0;
            }
            ("c", kind @ (Kind::Open | Kind::Empty)) => {
                let (c, r) = attr(t.raw, "r").and_then(cell_ref).unwrap_or((col + 1, row));
                col = c;
                let kind_attr = attr(t.raw, "t").unwrap_or("n");
                let style: usize = attr(t.raw, "s").and_then(|v| v.parse().ok()).unwrap_or(0);
                let (mut value, mut formula, mut inline) = (None, None, None);
                if kind == Kind::Open {
                    let mut j = i + 1;
                    while let Some(u) = tg.get(j) {
                        match (local(u.name), u.kind) {
                            ("c", Kind::Close) => break,
                            ("v", Kind::Open) => value = Some(inner(xml, &tg, j)),
                            ("f", Kind::Open) => formula = Some(inner(xml, &tg, j)),
                            ("is", Kind::Open) => {
                                let (s, end) = rich_text(xml, &tg, j, "is");
                                inline = Some(s);
                                j = end;
                            }
                            _ => {}
                        }
                        j += 1;
                    }
                    i = j;
                }
                let text = match kind_attr {
                    "s" => value.as_deref().and_then(|v| v.trim().parse::<usize>().ok()).and_then(|n| book.strings.get(n)).cloned().unwrap_or_default(),
                    "inlineStr" => inline.unwrap_or_default(),
                    "b" => if value.as_deref().map(str::trim) == Some("1") { "VERO".into() } else { "FALSO".into() },
                    "str" | "e" => value.unwrap_or_default(),
                    _ => match value {
                        Some(v) if book.date_styles.get(style).copied().unwrap_or(false) => v.trim().parse().map(|n| date_text(n, book.base1904)).unwrap_or(v),
                        Some(v) => number_text(&v),
                        None => String::new(),
                    },
                };
                let formula = formula.filter(|f| !f.trim().is_empty());
                if !text.is_empty() || formula.is_some() {
                    out.insert((r, c), Read { text, formula });
                }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

fn table_cell(s: &str) -> String {
    let one: String = s.replace(['\r', '\n', '\t'], " ").replace('|', "\\|");
    if one.chars().count() > CELL_CHARS {
        format!("{}…", one.chars().take(CELL_CHARS).collect::<String>())
    } else {
        one
    }
}

/// "A1:F20" → ((1,1),(6,20)).
fn range_of(s: &str) -> Option<((u32, u32), (u32, u32))> {
    let (a, b) = s.split_once(':').unwrap_or((s, s));
    let (c1, r1) = cell_ref(a)?;
    let (c2, r2) = cell_ref(b)?;
    Some(((c1.min(c2), r1.min(r2)), (c1.max(c2), r1.max(r2))))
}

/// A sheet as a Markdown table, column letters on top and row numbers on the
/// left; formulas after the table.
fn sheet_text(name: &str, cells: &BTreeMap<(u32, u32), Read>, range: Option<((u32, u32), (u32, u32))>) -> String {
    let inside = |r: u32, c: u32| range.map(|((c1, r1), (c2, r2))| r >= r1 && r <= r2 && c >= c1 && c <= c2).unwrap_or(true);
    let used: Vec<(&(u32, u32), &Read)> = cells.iter().filter(|((r, c), _)| inside(*r, *c)).collect();
    if used.is_empty() {
        return format!("## Foglio «{name}»\n(vuoto{})", if range.is_some() { " in quell'intervallo" } else { "" });
    }
    let first_row = used.iter().map(|((r, _), _)| *r).min().unwrap_or(1);
    let last_row = used.iter().map(|((r, _), _)| *r).max().unwrap_or(1);
    let first_col = used.iter().map(|((_, c), _)| *c).min().unwrap_or(1);
    let last_col = used.iter().map(|((_, c), _)| *c).max().unwrap_or(1);
    let shown_last_col = last_col.min(first_col + MAX_COLS - 1);
    let rows: Vec<u32> = {
        let mut v: Vec<u32> = used.iter().map(|((r, _), _)| *r).collect();
        v.dedup();
        v
    };
    let mut out = format!(
        "## Foglio «{name}» ({}{}:{}{}, {} righe con dati)\n",
        col_letters(first_col),
        first_row,
        col_letters(last_col),
        last_row,
        rows.len()
    );
    out.push_str("| |");
    for c in first_col..=shown_last_col {
        out.push_str(&format!(" {} |", col_letters(c)));
    }
    out.push_str("\n|---|");
    for _ in first_col..=shown_last_col {
        out.push_str("---|");
    }
    let mut formulas = Vec::new();
    for r in rows.iter().take(MAX_ROWS) {
        out.push_str(&format!("\n| {r} |"));
        for c in first_col..=shown_last_col {
            let cell = cells.get(&(*r, c)).filter(|_| inside(*r, c));
            out.push_str(&format!(" {} |", cell.map(|x| table_cell(&x.text)).unwrap_or_default()));
            if let Some(f) = cell.and_then(|x| x.formula.as_ref()) {
                formulas.push(format!("{}{r} ={}", col_letters(c), f.trim()));
            }
        }
    }
    if rows.len() > MAX_ROWS {
        let next = rows.get(MAX_ROWS).copied().unwrap_or(last_row);
        out.push_str(&format!(
            "\n\n[… altre {} righe: leggile con range, es. «{}{}:{}{}».]",
            rows.len() - MAX_ROWS,
            col_letters(first_col),
            next,
            col_letters(last_col),
            (next + MAX_ROWS as u32 - 1).min(last_row)
        ));
    }
    if last_col > shown_last_col {
        out.push_str(&format!("\n\n[… colonne fino a {}: leggile con range.]", col_letters(last_col)));
    }
    if !formulas.is_empty() {
        let n = formulas.len();
        out.push_str("\n\nFormule (il valore in tabella è l'ultimo calcolato da Excel):\n");
        out.push_str(&formulas.into_iter().take(300).collect::<Vec<_>>().join("\n"));
        if n > 300 {
            out.push_str(&format!("\n[… altre {} formule.]", n - 300));
        }
    }
    out
}

/// The whole workbook as text (docx::text_of_file).
pub fn markdown(bytes: &[u8]) -> Result<String, String> {
    read_text(bytes, "", "")
}

/// The workbook, one sheet (`sheet`: its name, empty = all) or one range of it.
pub fn read_text(bytes: &[u8], sheet: &str, range: &str) -> Result<String, String> {
    let book = open(bytes)?;
    let range = if range.trim().is_empty() {
        None
    } else {
        Some(range_of(range.trim()).ok_or_else(|| format!("Intervallo «{range}» non valido: usa celle come A1:F50."))?)
    };
    let mut parts = vec![format!(
        "Cartella di lavoro di Excel, {} fogli: {}. Le celle si chiamano colonna e riga (B3).",
        book.sheets.len(),
        book.sheets.iter().map(|(n, _)| format!("«{n}»")).collect::<Vec<_>>().join(", ")
    )];
    let mut found = false;
    for (name, path) in &book.sheets {
        if !sheet.trim().is_empty() && !name.eq_ignore_ascii_case(sheet.trim()) {
            continue;
        }
        found = true;
        let xml = text_of(&book.entries, path).unwrap_or_default();
        parts.push(sheet_text(name, &cells(&book, &xml), range));
    }
    if !found {
        return Err(format!("Il foglio «{sheet}» non c'è: ci sono {}.", book.sheets.iter().map(|(n, _)| format!("«{n}»")).collect::<Vec<_>>().join(", ")));
    }
    Ok(parts.join("\n\n"))
}

// ---------------------------------------------------------------- writing cells

/// What a JSON value becomes in a cell.
#[derive(Debug, PartialEq)]
enum Put {
    Empty,
    Number(String),
    Bool(bool),
    Formula(String),
    Date(f64),
    Text(String),
}

fn put_of(v: &Value) -> Put {
    match v {
        Value::Null => Put::Empty,
        Value::Bool(b) => Put::Bool(*b),
        Value::Number(n) => Put::Number(n.to_string()),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                Put::Empty
            } else if let Some(f) = t.strip_prefix('=').filter(|f| !f.trim().is_empty()) {
                Put::Formula(f.trim().to_string())
            } else if let Some(d) = date_serial(t) {
                Put::Date(d)
            } else if is_plain_number(t) {
                Put::Number(t.to_string())
            } else {
                Put::Text(s.clone())
            }
        }
        other => Put::Text(other.to_string()),
    }
}

/// "12", "-3.5", "0.25": a number; "007", "1.234,5", "1e5" stay text (codes).
fn is_plain_number(t: &str) -> bool {
    let body = t.strip_prefix('-').unwrap_or(t);
    let (int, frac) = body.split_once('.').unwrap_or((body, ""));
    !int.is_empty()
        && int.chars().all(|c| c.is_ascii_digit())
        && frac.chars().all(|c| c.is_ascii_digit())
        && !(body.contains('.') && frac.is_empty())
        && !(int.len() > 1 && int.starts_with('0'))
        && int.len() <= 15
}

/// A `<c>` element. `prefix`: the sheet's namespace prefix ("" or "x:").
fn cell_xml(p: &str, at: &str, style: Option<u32>, put: &Put) -> String {
    let s = style.filter(|s| *s > 0).map(|s| format!(" s=\"{s}\"")).unwrap_or_default();
    match put {
        Put::Empty => format!("<{p}c r=\"{at}\"{s}/>"),
        Put::Number(n) => format!("<{p}c r=\"{at}\"{s}><{p}v>{n}</{p}v></{p}c>"),
        Put::Date(d) => format!("<{p}c r=\"{at}\"{s}><{p}v>{d}</{p}v></{p}c>"),
        Put::Bool(b) => format!("<{p}c r=\"{at}\"{s} t=\"b\"><{p}v>{}</{p}v></{p}c>", if *b { 1 } else { 0 }),
        Put::Formula(f) => format!("<{p}c r=\"{at}\"{s}><{p}f>{}</{p}f></{p}c>", escape(f)),
        Put::Text(t) => format!("<{p}c r=\"{at}\"{s} t=\"inlineStr\"><{p}is><{p}t xml:space=\"preserve\">{}</{p}t></{p}is></{p}c>", escape(t)),
    }
}

// ---------------------------------------------------------------- create

const CONTENT_TYPES_HEAD: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>"#;

const ROOT_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;

/// Styles: 0 normal, 1 bold (the first row), 2 date, 3 bold date.
const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="2"><font><sz val="11"/><name val="Calibri"/><family val="2"/></font><font><b/><sz val="11"/><name val="Calibri"/><family val="2"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="4"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="0" xfId="0" applyFont="1"/><xf numFmtId="14" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/><xf numFmtId="14" fontId="1" fillId="0" borderId="0" xfId="0" applyFont="1" applyNumberFormat="1"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#;

const MAIN_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A sheet's name as Excel takes it: no []:*?/\, at most 31 characters, unique.
fn sheet_name(given: &str, n: usize, taken: &[String]) -> String {
    let clean: String = given.chars().filter(|c| !"[]:*?/\\".contains(*c)).collect::<String>().trim().trim_matches('\'').chars().take(31).collect();
    let base = if clean.is_empty() { format!("Foglio{n}") } else { clean };
    let mut name = base.clone();
    let mut k = 2;
    while taken.iter().any(|t| t.eq_ignore_ascii_case(&name)) {
        let tail = format!(" ({k})");
        name = format!("{}{tail}", base.chars().take(31 - tail.chars().count()).collect::<String>());
        k += 1;
    }
    name
}

/// A new workbook. `sheets`: [{ name, rows: [[value, …], …] }]; the first row
/// of each sheet in bold and frozen when `header`.
pub fn create(sheets: &[Value], header: bool) -> Result<Vec<u8>, String> {
    if sheets.is_empty() {
        return Err("Mancano i fogli: sheets [{ name, rows: [[…], …] }].".into());
    }
    if sheets.len() > 50 {
        return Err("Al massimo 50 fogli.".into());
    }
    let mut names: Vec<String> = Vec::new();
    let mut files = Vec::new();
    let mut total = 0usize;
    for (i, sh) in sheets.iter().enumerate() {
        let name = sheet_name(sh.get("name").and_then(Value::as_str).unwrap_or_default(), i + 1, &names);
        let rows = sh.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
        let mut widths: BTreeMap<u32, usize> = BTreeMap::new();
        let mut data = String::new();
        for (r, row) in rows.iter().enumerate() {
            let r = r as u32 + 1;
            let values = row.as_array().cloned().unwrap_or_else(|| vec![row.clone()]);
            total += values.len();
            if total > MAX_CELLS {
                return Err(format!("Al massimo {MAX_CELLS} celle per volta."));
            }
            data.push_str(&format!("<row r=\"{r}\">"));
            for (c, v) in values.iter().enumerate() {
                let c = c as u32 + 1;
                let put = put_of(v);
                if put == Put::Empty {
                    continue;
                }
                let bold = header && r == 1;
                let style = match (&put, bold) {
                    (Put::Date(_), true) => 3,
                    (Put::Date(_), false) => 2,
                    (_, true) => 1,
                    _ => 0,
                };
                let len = match &put {
                    Put::Text(t) => t.chars().count(),
                    Put::Date(_) => 10,
                    Put::Number(n) => n.len() + 2,
                    _ => 8,
                };
                let w = widths.entry(c).or_insert(0);
                *w = (*w).max(len);
                data.push_str(&cell_xml("", &format!("{}{r}", col_letters(c)), Some(style), &put));
            }
            data.push_str("</row>");
        }
        let cols = if widths.is_empty() {
            String::new()
        } else {
            let parts: String = widths.iter().map(|(c, w)| format!("<col min=\"{c}\" max=\"{c}\" width=\"{}\" customWidth=\"1\"/>", (*w as f64 * 1.15 + 2.0).clamp(8.0, 60.0).round())).collect();
            format!("<cols>{parts}</cols>")
        };
        let view = if header && rows.len() > 1 {
            r#"<sheetViews><sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews>"#
        } else {
            r#"<sheetViews><sheetView workbookViewId="0"/></sheetViews>"#
        };
        files.push(format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<worksheet xmlns=\"{MAIN_NS}\" xmlns:r=\"{REL_NS}\">{view}<sheetFormatPr defaultRowHeight=\"15\"/>{cols}<sheetData>{data}</sheetData></worksheet>"));
        names.push(name);
    }
    let mut types = CONTENT_TYPES_HEAD.to_string();
    let mut book_sheets = String::new();
    let mut rels = String::new();
    for (i, name) in names.iter().enumerate() {
        let n = i + 1;
        types.push_str(&format!("<Override PartName=\"/xl/worksheets/sheet{n}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>"));
        book_sheets.push_str(&format!("<sheet name=\"{}\" sheetId=\"{n}\" r:id=\"rId{n}\"/>", escape(name)));
        rels.push_str(&format!("<Relationship Id=\"rId{n}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{n}.xml\"/>"));
    }
    types.push_str("</Types>");
    let styles_id = names.len() + 1;
    rels.push_str(&format!("<Relationship Id=\"rId{styles_id}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>"));
    let workbook = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<workbook xmlns=\"{MAIN_NS}\" xmlns:r=\"{REL_NS}\"><bookViews><workbookView/></bookViews><sheets>{book_sheets}</sheets><calcPr calcId=\"191029\" fullCalcOnLoad=\"1\"/></workbook>");
    let mut entries = vec![
        ("[Content_Types].xml".to_string(), types.into_bytes()),
        ("_rels/.rels".to_string(), ROOT_RELS.as_bytes().to_vec()),
        ("xl/workbook.xml".to_string(), workbook.into_bytes()),
        ("xl/_rels/workbook.xml.rels".to_string(), format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{rels}</Relationships>").into_bytes()),
        ("xl/styles.xml".to_string(), STYLES.as_bytes().to_vec()),
    ];
    for (i, f) in files.into_iter().enumerate() {
        entries.push((format!("xl/worksheets/sheet{}.xml", i + 1), f.into_bytes()));
    }
    crate::ooxzip::write(&entries)
}

// ---------------------------------------------------------------- edit

/// A row of a sheet being edited: its opening tag (without `r`'s neighbours
/// changed) and its cells as they are in the file.
struct Row {
    open: String,
    cells: BTreeMap<u32, String>,
}

struct Sheet {
    prefix: String,
    head: String,
    rows: BTreeMap<u32, Row>,
    tail: String,
}

/// `<row …>` without `spans` (it would be wrong after an edit) and with `r`.
fn row_open(raw: &str, r: u32, prefix: &str) -> String {
    let body = raw.trim_start_matches('<').trim_end_matches('>').trim_end_matches('/');
    let mut parts: Vec<String> = Vec::new();
    let mut rest = body.get(body.find(char::is_whitespace).unwrap_or(body.len())..).unwrap_or_default().trim();
    // attributes: name="value" pairs
    while !rest.is_empty() {
        let Some(eq) = rest.find('=') else { break };
        let name = rest.get(..eq).unwrap_or_default().trim().to_string();
        let after = rest.get(eq + 1..).unwrap_or_default().trim_start();
        let q = after.chars().next().unwrap_or('"');
        let Some(close) = after.get(1..).and_then(|a| a.find(q)) else { break };
        let value = after.get(1..1 + close).unwrap_or_default();
        if name != "spans" && name != "r" {
            parts.push(format!("{name}=\"{value}\""));
        }
        rest = after.get(close + 2..).unwrap_or_default().trim_start();
    }
    let extra = if parts.is_empty() { String::new() } else { format!(" {}", parts.join(" ")) };
    format!("<{prefix}row r=\"{r}\"{extra}>")
}

fn parse_sheet(xml: &str) -> Result<Sheet, String> {
    let tg = tags(xml);
    let sd = tg.iter().position(|t| local(t.name) == "sheetData").ok_or("Il foglio non ha celle (sheetData).")?;
    let open = tg.get(sd).ok_or("")?;
    let prefix = open.name.strip_suffix("sheetData").unwrap_or_default().to_string();
    if open.kind == Kind::Empty {
        return Ok(Sheet {
            head: format!("{}<{prefix}sheetData>", xml.get(..open.start).unwrap_or_default()),
            tail: format!("</{prefix}sheetData>{}", xml.get(open.end..).unwrap_or_default()),
            prefix,
            rows: BTreeMap::new(),
        });
    }
    let close = tg.iter().enumerate().skip(sd + 1).find(|(_, t)| local(t.name) == "sheetData" && t.kind == Kind::Close).map(|(i, _)| i).ok_or("Foglio non valido.")?;
    let mut rows = BTreeMap::new();
    let (mut r, mut i) = (0u32, sd + 1);
    while i < close {
        let Some(t) = tg.get(i) else { break };
        if local(t.name) == "row" && matches!(t.kind, Kind::Open | Kind::Empty) {
            r = attr(t.raw, "r").and_then(|v| v.parse().ok()).unwrap_or(r + 1);
            let mut row = Row { open: row_open(t.raw, r, &prefix), cells: BTreeMap::new() };
            if t.kind == Kind::Open {
                let mut col = 0u32;
                let mut j = i + 1;
                while let Some(u) = tg.get(j) {
                    if local(u.name) == "row" && u.kind == Kind::Close {
                        break;
                    }
                    if local(u.name) == "c" && matches!(u.kind, Kind::Open | Kind::Empty) {
                        let end = if u.kind == Kind::Empty {
                            u.end
                        } else {
                            let k = (j + 1..close).find(|k| tg.get(*k).is_some_and(|x| local(x.name) == "c" && x.kind == Kind::Close)).ok_or("Cella non chiusa.")?;
                            j = k;
                            tg.get(k).map(|x| x.end).unwrap_or(u.end)
                        };
                        let mut text = xml.get(u.start..end).unwrap_or_default().to_string();
                        col = match attr(u.raw, "r").and_then(cell_ref) {
                            Some((c, _)) => c,
                            None => {
                                // Give it its address, or a cell put before it would move it.
                                let c = col + 1;
                                text = text.replacen(&format!("<{prefix}c"), &format!("<{prefix}c r=\"{}{r}\"", col_letters(c)), 1);
                                c
                            }
                        };
                        row.cells.insert(col, text);
                    }
                    j += 1;
                }
                i = j;
            }
            rows.insert(r, row);
        }
        i += 1;
    }
    let close_tag = tg.get(close).ok_or("")?;
    Ok(Sheet {
        head: xml.get(..open.end).unwrap_or_default().to_string(),
        tail: xml.get(close_tag.start..).unwrap_or_default().to_string(),
        prefix,
        rows,
    })
}

fn style_of(cell: &str) -> Option<u32> {
    tags(cell).first().and_then(|t| attr(t.raw, "s")).and_then(|v| v.parse().ok())
}

/// The master of a shared formula: other cells copy it, it cannot change.
fn shared_master(cell: &str) -> bool {
    tags(cell).iter().any(|t| local(t.name) == "f" && attr(t.raw, "t") == Some("shared") && attr(t.raw, "ref").is_some())
}

/// A date style for new date cells: an `xf` with format 14 added to `cellXfs`.
fn add_date_style(styles: &str) -> Option<(String, u32)> {
    let tg = tags(styles);
    let open = tg.iter().position(|t| local(t.name) == "cellXfs" && t.kind == Kind::Open)?;
    let close = tg.iter().enumerate().skip(open).find(|(_, t)| local(t.name) == "cellXfs" && t.kind == Kind::Close).map(|(i, _)| i)?;
    let prefix = tg.get(open)?.name.strip_suffix("cellXfs").unwrap_or_default();
    let mut depth = 0;
    let mut count = 0u32;
    for t in tg.get(open + 1..close)? {
        if local(t.name) == "xf" {
            match t.kind {
                Kind::Open => {
                    if depth == 0 {
                        count += 1;
                    }
                    depth += 1;
                }
                Kind::Empty if depth == 0 => count += 1,
                Kind::Close => depth -= 1,
                _ => {}
            }
        }
    }
    let at = tg.get(close)?.start;
    let open_tag = tg.get(open)?;
    let new_open = match attr(open_tag.raw, "count") {
        Some(c) => open_tag.raw.replacen(&format!("count=\"{c}\""), &format!("count=\"{}\"", count + 1), 1),
        None => open_tag.raw.to_string(),
    };
    let xf = format!("<{prefix}xf numFmtId=\"14\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/>");
    let out = format!("{}{}{}{}{}", styles.get(..open_tag.start)?, new_open, styles.get(open_tag.end..at)?, xf, styles.get(at..)?);
    Some((out, count))
}

/// What an edit did, for the chat.
pub struct Edited {
    pub bytes: Vec<u8>,
    pub sheet: String,
    pub cells: usize,
    pub rows: Vec<u32>,
}

/// Cells set by address ("B3", or "Foglio2!B3") and rows appended under the
/// last one of `sheet` (empty = the first sheet).
pub fn edit(bytes: &[u8], sheet: &str, set: &serde_json::Map<String, Value>, append: &[Value]) -> Result<Edited, String> {
    if set.is_empty() && append.is_empty() {
        return Err("Niente da cambiare: dai cells ({ \"B3\": valore }) o append ([[…], …]).".into());
    }
    if set.len() + append.iter().map(|r| r.as_array().map(Vec::len).unwrap_or(1)).sum::<usize>() > MAX_CELLS {
        return Err(format!("Al massimo {MAX_CELLS} celle per volta."));
    }
    let book = open(bytes)?;
    let default_sheet = if sheet.trim().is_empty() {
        book.sheets.first().map(|s| s.0.clone()).unwrap_or_default()
    } else {
        book.sheets.iter().find(|s| s.0.eq_ignore_ascii_case(sheet.trim())).map(|s| s.0.clone()).ok_or_else(|| format!("Il foglio «{sheet}» non c'è: ci sono {}.", book.sheets.iter().map(|(n, _)| format!("«{n}»")).collect::<Vec<_>>().join(", ")))?
    };
    // Group the changes by sheet.
    let mut by_sheet: BTreeMap<String, Vec<((u32, u32), Put)>> = BTreeMap::new();
    for (k, v) in set {
        let (name, at) = match k.rsplit_once('!') {
            Some((n, a)) => (n.trim().trim_matches('\'').to_string(), a),
            None => (default_sheet.clone(), k.as_str()),
        };
        let name = book.sheets.iter().find(|s| s.0.eq_ignore_ascii_case(&name)).map(|s| s.0.clone()).ok_or_else(|| format!("Il foglio «{name}» non c'è."))?;
        let (c, r) = cell_ref(at).ok_or_else(|| format!("«{k}» non è una cella: usa colonna e riga, es. B3."))?;
        by_sheet.entry(name).or_default().push(((r, c), put_of(v)));
    }
    let mut entries = book.entries.clone();
    let mut styles = text_of(&entries, "xl/styles.xml");
    let mut date_style: Option<u32> = None;
    let mut total = 0;
    let mut appended = Vec::new();
    let names: Vec<String> = by_sheet.keys().cloned().chain(std::iter::once(default_sheet.clone()).filter(|_| !append.is_empty())).collect();
    let mut done_sheets = std::collections::HashSet::new();
    for name in names {
        if !done_sheets.insert(name.clone()) {
            continue;
        }
        let path = book.sheets.iter().find(|s| s.0 == name).map(|s| s.1.clone()).ok_or("")?;
        let xml = text_of(&entries, &path).unwrap_or_default();
        let mut sh = parse_sheet(&xml)?;
        let p = sh.prefix.clone();
        let mut changes = by_sheet.remove(&name).unwrap_or_default();
        if name == default_sheet && !append.is_empty() {
            let last = sh.rows.iter().rev().find(|(_, row)| !row.cells.is_empty()).map(|(r, _)| *r).unwrap_or(0);
            for (i, row) in append.iter().enumerate() {
                let r = last + 1 + i as u32;
                appended.push(r);
                let values = row.as_array().cloned().unwrap_or_else(|| vec![row.clone()]);
                for (c, v) in values.iter().enumerate() {
                    changes.push(((r, c as u32 + 1), put_of(v)));
                }
            }
        }
        for ((r, c), put) in changes {
            let at = format!("{}{r}", col_letters(c));
            let existing = sh.rows.get(&r).and_then(|row| row.cells.get(&c)).cloned();
            if existing.as_deref().is_some_and(shared_master) {
                return Err(format!("{at} ha una formula condivisa da altre celle: cambiarla romperebbe le altre. Scegli un'altra cella o fallo in Excel."));
            }
            // The cell's own style, else the one of the cell above (new rows).
            // (the nearest cell above in the column, within 3 rows: never the header's bold by skipping plain cells)
            let mut style = match &existing {
                Some(x) => style_of(x),
                None => (1..r).rev().take(3).find_map(|up| sh.rows.get(&up).and_then(|row| row.cells.get(&c))).and_then(|x| style_of(x)),
            };
            if let Put::Date(_) = put {
                let is_date = style.and_then(|s| book.date_styles.get(s as usize).copied()).unwrap_or(false);
                if !is_date {
                    if date_style.is_none() {
                        if let Some((new, idx)) = styles.as_deref().and_then(add_date_style) {
                            styles = Some(new);
                            date_style = Some(idx);
                        }
                    }
                    style = date_style.or(style);
                }
            }
            let row = sh.rows.entry(r).or_insert_with(|| Row { open: format!("<{p}row r=\"{r}\">"), cells: BTreeMap::new() });
            row.cells.insert(c, cell_xml(&p, &at, style, &put));
            total += 1;
        }
        // The sheet again, and its dimension.
        let mut data = String::new();
        let (mut min_r, mut max_r, mut min_c, mut max_c) = (u32::MAX, 0, u32::MAX, 0);
        for (r, row) in &sh.rows {
            if row.cells.is_empty() {
                data.push_str(&format!("{}</{p}row>", row.open));
                continue;
            }
            data.push_str(&row.open);
            for (c, cell) in &row.cells {
                data.push_str(cell);
                min_r = min_r.min(*r);
                max_r = max_r.max(*r);
                min_c = min_c.min(*c);
                max_c = max_c.max(*c);
            }
            data.push_str(&format!("</{p}row>"));
        }
        let mut head = std::mem::take(&mut sh.head);
        if max_r > 0 {
            let dim = format!("{}{min_r}:{}{max_r}", col_letters(min_c), col_letters(max_c));
            if let Some(t) = tags(&head).into_iter().find(|t| local(t.name) == "dimension") {
                let new = format!("<{p}dimension ref=\"{dim}\"/>");
                head = format!("{}{new}{}", head.get(..t.start).unwrap_or_default(), head.get(t.end..).unwrap_or_default());
            }
        }
        let new_xml = format!("{head}{data}{}", sh.tail);
        if let Some(e) = entries.iter_mut().find(|(n, _)| n.eq_ignore_ascii_case(&path)) {
            e.1 = new_xml.into_bytes();
        }
    }
    if let (Some(s), Some(_)) = (&styles, date_style) {
        if let Some(e) = entries.iter_mut().find(|(n, _)| n.eq_ignore_ascii_case("xl/styles.xml")) {
            e.1 = s.clone().into_bytes();
        }
    }
    recompute_on_open(&mut entries);
    Ok(Edited { bytes: crate::ooxzip::write(&entries)?, sheet: default_sheet, cells: total, rows: appended })
}

/// Excel recomputes every formula when it opens the file; the calculation
/// chain of before (it would name cells that changed) goes.
fn recompute_on_open(entries: &mut Vec<(String, Vec<u8>)>) {
    entries.retain(|(n, _)| !n.eq_ignore_ascii_case("xl/calcChain.xml"));
    for (name, bytes) in entries.iter_mut() {
        let lower = name.to_lowercase();
        let mut s = String::from_utf8_lossy(bytes).into_owned();
        if lower == "xl/_rels/workbook.xml.rels" || lower == "[content_types].xml" {
            let drop: Vec<(usize, usize)> = tags(&s).iter().filter(|t| t.raw.contains("calcChain")).map(|t| (t.start, t.end)).collect();
            for (a, b) in drop.into_iter().rev() {
                s = format!("{}{}", s.get(..a).unwrap_or_default(), s.get(b..).unwrap_or_default());
            }
        } else if lower == "xl/workbook.xml" {
            let tg = tags(&s);
            if let Some(t) = tg.iter().find(|t| local(t.name) == "calcPr") {
                if attr(t.raw, "fullCalcOnLoad").is_none() {
                    let new = t.raw.replacen(&format!("<{}", t.name), &format!("<{} fullCalcOnLoad=\"1\"", t.name), 1);
                    s = format!("{}{new}{}", s.get(..t.start).unwrap_or_default(), s.get(t.end..).unwrap_or_default());
                }
            } else if let Some(t) = tg.iter().find(|t| local(t.name) == "workbook" && t.kind == Kind::Close) {
                let p = t.name.strip_suffix("workbook").unwrap_or_default();
                // calcPr goes after sheets / definedNames and before the extensions.
                let at = tg.iter().find(|x| matches!(local(x.name), "oleSize" | "customWorkbookViews" | "pivotCaches" | "smartTagPr" | "smartTagTypes" | "webPublishing" | "fileRecoveryPr" | "webPublishObjects" | "extLst") && x.kind != Kind::Close).map(|x| x.start).unwrap_or(t.start);
                s = format!("{}<{p}calcPr fullCalcOnLoad=\"1\"/>{}", s.get(..at).unwrap_or_default(), s.get(at..).unwrap_or_default());
            }
        } else {
            continue;
        }
        *bytes = s.into_bytes();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn addresses() {
        assert_eq!(col_number("A"), Some(1));
        assert_eq!(col_number("Z"), Some(26));
        assert_eq!(col_number("AA"), Some(27));
        assert_eq!(col_letters(28), "AB");
        assert_eq!(col_letters(16384), "XFD");
        assert_eq!(cell_ref("$B$3"), Some((2, 3)));
        assert_eq!(cell_ref("B0"), None);
        assert_eq!(cell_ref("3B"), None);
    }

    #[test]
    fn dates_both_ways() {
        assert_eq!(date_serial("15/01/2027"), Some(46402.0));
        assert_eq!(date_serial("2027-01-15"), Some(46402.0));
        assert_eq!(date_serial("31/02/2027"), None);
        assert_eq!(date_serial("12/2027"), None);
        assert_eq!(date_text(46402.0, false), "15/01/2027");
        assert_eq!(date_text(46402.5, false), "15/01/2027 12:00");
        assert!(is_date_code("dd/mm/yyyy"));
        assert!(is_date_code("[$-410]d mmmm yyyy"));
        assert!(!is_date_code("#,##0.00 \"€\""));
        assert!(!is_date_code("0%"));
    }

    #[test]
    fn values_keep_their_kind() {
        assert_eq!(put_of(&json!(12.5)), Put::Number("12.5".into()));
        assert_eq!(put_of(&json!("12.5")), Put::Number("12.5".into()));
        assert_eq!(put_of(&json!("00123")), Put::Text("00123".into()), "a code stays text");
        assert_eq!(put_of(&json!("1.234,50")), Put::Text("1.234,50".into()));
        assert_eq!(put_of(&json!("=SUM(B2:B4)")), Put::Formula("SUM(B2:B4)".into()));
        assert_eq!(put_of(&json!("01/02/2027")), Put::Date(46419.0));
        assert_eq!(put_of(&json!(null)), Put::Empty);
        assert_eq!(put_of(&json!(true)), Put::Bool(true));
    }

    fn sample() -> Vec<u8> {
        create(
            &[json!({ "name": "Listino", "rows": [["Codice", "Prodotto", "Prezzo", "Data"], ["00123", "Mouse <senza fili>", 12.5, "15/01/2027"], ["A2", "Tastiera | IT", 30, "16/01/2027"], ["", "Totale", "=SUM(C2:C3)", null]] }), json!({ "name": "Note", "rows": [["ok"]] })],
            true,
        )
        .unwrap()
    }

    #[test]
    fn creates_and_reads_back() {
        let text = markdown(&sample()).unwrap();
        println!("{text}");
        assert!(text.contains("2 fogli: «Listino», «Note»"));
        assert!(text.contains("| 2 | 00123 | Mouse <senza fili> | 12.5 | 15/01/2027 |"));
        assert!(text.contains("Tastiera \\| IT"));
        assert!(text.contains("C4 =SUM(C2:C3)"));
        assert!(text.contains("## Foglio «Note»"));
        let one = read_text(&sample(), "note", "").unwrap();
        assert!(!one.contains("Foglio «Listino»"), "{one}");
        assert!(read_text(&sample(), "Altro", "").is_err());
        let part = read_text(&sample(), "Listino", "B2:C3").unwrap();
        assert!(part.contains("| 3 | Tastiera \\| IT | 30 |"), "{part}");
        assert!(!part.contains("Codice"));
    }

    #[test]
    fn edits_cells_and_appends_rows_in_a_copy() {
        let before = sample();
        let set = json!({ "C2": 13.9, "B3": "Tastiera US", "Note!B1": "nuova" });
        let e = edit(&before, "Listino", set.as_object().unwrap(), &[json!(["B9", "Cavo", 4, "20/01/2027"])]).unwrap();
        assert_eq!(e.cells, 7);
        assert_eq!(e.rows, vec![5]);
        let text = markdown(&e.bytes).unwrap();
        println!("{text}");
        assert!(text.contains("| 2 | 00123 | Mouse <senza fili> | 13.9 | 15/01/2027 |"));
        assert!(text.contains("| 3 | A2 | Tastiera US | 30 | 16/01/2027 |"));
        assert!(text.contains("| 5 | B9 | Cavo | 4 | 20/01/2027 |"), "the date keeps the date style of the cell above");
        assert!(text.contains("| 1 | ok | nuova |"));
        let entries = crate::ooxzip::read(&e.bytes).unwrap();
        let wb = text_of(&entries, "xl/workbook.xml").unwrap();
        assert!(wb.contains("fullCalcOnLoad=\"1\""));
        let sheet1 = text_of(&entries, "xl/worksheets/sheet1.xml").unwrap();
        assert!(sheet1.contains("<dimension ref=") || !sheet1.contains("dimension"));
        // The original is untouched.
        assert!(markdown(&before).unwrap().contains("| 2 | 00123 | Mouse <senza fili> | 12.5 |"));
    }

    #[test]
    fn new_dates_get_a_date_style() {
        let book = create(&[json!({ "name": "A", "rows": [["x"]] })], false).unwrap();
        let e = edit(&book, "", json!({ "B5": "01/03/2027" }).as_object().unwrap(), &[]).unwrap();
        assert!(markdown(&e.bytes).unwrap().contains("01/03/2027"));
    }

    #[test]
    fn shared_formula_masters_stay() {
        let sheet = r#"<worksheet xmlns="x"><sheetData><row r="1" spans="1:2"><c r="A1"><f t="shared" ref="A1:A3" si="0">B1*2</f><v>2</v></c><c r="B1"><v>1</v></c></row></sheetData></worksheet>"#;
        let mut entries = crate::ooxzip::read(&create(&[json!({ "name": "S", "rows": [] })], false).unwrap()).unwrap();
        for e in entries.iter_mut() {
            if e.0 == "xl/worksheets/sheet1.xml" {
                e.1 = sheet.as_bytes().to_vec();
            }
        }
        let bytes = crate::ooxzip::write(&entries).unwrap();
        assert!(edit(&bytes, "", json!({ "A1": 5 }).as_object().unwrap(), &[]).is_err());
        let ok = edit(&bytes, "", json!({ "B1": 5 }).as_object().unwrap(), &[]).unwrap();
        let s = text_of(&crate::ooxzip::read(&ok.bytes).unwrap(), "xl/worksheets/sheet1.xml").unwrap();
        assert!(s.contains(r#"<row r="1">"#), "spans dropped: {s}");
        assert!(s.contains(r#"<c r="B1"><v>5</v></c>"#), "{s}");
    }

    #[test]
    fn old_excel_files_are_refused() {
        assert!(markdown(&[0xD0, 0xCF, 0x11, 0xE0, 0, 0]).unwrap_err().contains(".xls"));
    }

    /// By hand: `EI_OUT=<folder> cargo test --lib xlsx::tests::write_samples -- --ignored`
    /// writes a new workbook and an edited copy, to open in Excel.
    #[test]
    #[ignore]
    fn write_samples() {
        let dir = std::path::PathBuf::from(std::env::var("EI_OUT").expect("EI_OUT"));
        let made = sample();
        std::fs::write(dir.join("nuovo.xlsx"), &made).unwrap();
        let set = json!({ "C2": 13.9, "B3": "Tastiera US", "F1": "Nota", "F2": "=C2*1.22", "Note!B1": "nuova" });
        let e = edit(&made, "Listino", set.as_object().unwrap(), &[json!(["B9", "Cavo", 4, "20/01/2027"])]).unwrap();
        std::fs::write(dir.join("aggiornato.xlsx"), &e.bytes).unwrap();
    }

    /// By hand: `EI_XLSX=<file.xlsx> cargo test --lib xlsx::tests::live -- --ignored --nocapture`
    /// reads a real workbook and writes an edited copy next to the temp folder.
    #[test]
    #[ignore]
    fn live() {
        let path = std::env::var("EI_XLSX").expect("EI_XLSX");
        let bytes = std::fs::read(&path).unwrap();
        let text = markdown(&bytes).unwrap();
        println!("{}", text.chars().take(6000).collect::<String>());
        let e = edit(&bytes, "", json!({ "A1": "provato da EasyIsland" }).as_object().unwrap(), &[json!(["riga aggiunta", 1, "01/01/2027"])]).unwrap();
        let out = std::env::temp_dir().join("easyisland-prova.xlsx");
        std::fs::write(&out, &e.bytes).unwrap();
        println!("\nscritto {}", out.display());
    }
}
