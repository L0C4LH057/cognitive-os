use calamine::{open_workbook_auto, Reader};
use quick_xml::events::Event;
use quick_xml::Reader as XmlReader;
use serde_json::Value;
use std::io::Read;
use std::path::Path;

pub struct ParsedDocument {
    pub text: String,
    #[allow(dead_code)]
    pub source_kind: &'static str,
}

/// Pure-Rust multi-format document parser (PDF, DOCX, XLSX/XLS, CSV, JSON/WhatsApp, TXT/MD).
pub fn parse_file(path: &Path, filename: &str) -> Result<ParsedDocument, String> {
    let ext = Path::new(filename)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "txt" | "md" | "log" | "rst" => parse_text(path),
        "csv" => parse_csv(path),
        "xlsx" | "xls" | "ods" => parse_spreadsheet(path),
        "docx" => parse_docx(path),
        "pdf" => parse_pdf(path),
        "json" => parse_json(path),
        _ => parse_text(path),
    }
}

fn parse_text(path: &Path) -> Result<ParsedDocument, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read failed: {e}"))?;
    Ok(ParsedDocument {
        text: String::from_utf8_lossy(&bytes).to_string(),
        source_kind: "text",
    })
}

fn parse_csv(path: &Path) -> Result<ParsedDocument, String> {
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .from_path(path)
        .map_err(|e| format!("csv open failed: {e}"))?;

    let mut out = String::new();
    if let Ok(headers) = rdr.headers() {
        out.push_str(&headers.iter().collect::<Vec<_>>().join(" | "));
        out.push('\n');
    }
    for (i, result) in rdr.records().enumerate() {
        if i >= 500 {
            break;
        }
        if let Ok(record) = result {
            out.push_str(&record.iter().collect::<Vec<_>>().join(" | "));
            out.push('\n');
        }
    }
    Ok(ParsedDocument {
        text: out,
        source_kind: "csv",
    })
}

fn parse_spreadsheet(path: &Path) -> Result<ParsedDocument, String> {
    let mut workbook = open_workbook_auto(path).map_err(|e| format!("excel open failed: {e}"))?;
    let mut out = String::new();
    for sheet_name in workbook.sheet_names().to_vec() {
        if let Ok(range) = workbook.worksheet_range(&sheet_name) {
            out.push_str(&format!("Sheet: {sheet_name}\n"));
            for (i, row) in range.rows().enumerate() {
                if i >= 500 {
                    break;
                }
                let line: Vec<String> = row.iter().map(|c| c.to_string()).collect();
                out.push_str(&line.join(" | "));
                out.push('\n');
            }
        }
    }
    Ok(ParsedDocument {
        text: out,
        source_kind: "spreadsheet",
    })
}

fn parse_docx(path: &Path) -> Result<ParsedDocument, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("docx open failed: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("docx zip failed: {e}"))?;
    let mut xml_file = archive
        .by_name("word/document.xml")
        .map_err(|e| format!("missing word/document.xml: {e}"))?;
    let mut xml = String::new();
    xml_file
        .read_to_string(&mut xml)
        .map_err(|e| format!("read docx xml failed: {e}"))?;

    let mut reader = XmlReader::from_str(&xml);
    let mut out = String::new();
    let mut in_text = false;
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) if e.name().as_ref().ends_with(b":t") || e.name().as_ref() == b"t" => {
                in_text = true;
            }
            Ok(Event::End(e)) if e.name().as_ref().ends_with(b":t") || e.name().as_ref() == b"t" => {
                in_text = false;
            }
            Ok(Event::End(e)) if e.name().as_ref().ends_with(b":p") || e.name().as_ref() == b"p" => {
                out.push('\n');
            }
            Ok(Event::Text(t)) if in_text => {
                if let Ok(s) = t.unescape() {
                    out.push_str(&s);
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(ParsedDocument {
        text: out,
        source_kind: "docx",
    })
}

fn parse_pdf(path: &Path) -> Result<ParsedDocument, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("pdf read failed: {e}"))?;
    let text = pdf_extract::extract_text_from_mem(&bytes)
        .map_err(|e| format!("pdf extract failed: {e}"))?;
    Ok(ParsedDocument {
        text,
        source_kind: "pdf",
    })
}

fn parse_json(path: &Path) -> Result<ParsedDocument, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("json read failed: {e}"))?;
    let val: Value = serde_json::from_str(&raw).map_err(|e| format!("json parse failed: {e}"))?;

    if let Some(arr) = val.as_array() {
        if let Some(first) = arr.first().and_then(|v| v.as_object()) {
            if first.contains_key("message") || first.contains_key("text") {
                let mut lines = Vec::new();
                for item in arr {
                    let sender = item
                        .get("from")
                        .or_else(|| item.get("sender"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("System");
                    let content = item
                        .get("message")
                        .or_else(|| item.get("text"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let ts = item
                        .get("timestamp")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if !content.is_empty() {
                        if ts.is_empty() {
                            lines.push(format!("{sender}: {content}"));
                        } else {
                            lines.push(format!("[{ts}] {sender}: {content}"));
                        }
                    }
                }
                return Ok(ParsedDocument {
                    text: lines.join("\n"),
                    source_kind: "whatsapp_export",
                });
            }
        }
    }

    Ok(ParsedDocument {
        text: serde_json::to_string_pretty(&val).unwrap_or(raw),
        source_kind: "json",
    })
}
