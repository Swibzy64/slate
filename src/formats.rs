use std::path::Path;

pub const FORMAT_PAIRS: &[(&str, &[&str])] = &[
    ("Plain Text (*.txt)", &["txt"]),
    ("Markdown (*.md)", &["md", "markdown"]),
    ("JSON (*.json)", &["json"]),
    ("YAML (*.yaml;*.yml)", &["yaml", "yml"]),
    ("TOML (*.toml)", &["toml"]),
    ("CSV (*.csv)", &["csv"]),
    ("XML (*.xml)", &["xml"]),
    ("HTML (*.html;*.htm)", &["html", "htm"]),
    ("CSS (*.css)", &["css"]),
    ("JavaScript (*.js)", &["js", "mjs", "cjs"]),
    ("TypeScript (*.ts;*.tsx)", &["ts", "tsx"]),
    ("Rust (*.rs)", &["rs"]),
    ("Python (*.py)", &["py"]),
    ("SQL (*.sql)", &["sql"]),
    ("Log (*.log)", &["log"]),
    ("Config (*.ini;*.cfg;*.conf)", &["ini", "cfg", "conf", "env"]),
    ("Script (*.ps1;*.bat;*.sh)", &["ps1", "bat", "cmd", "sh"]),
    ("All Files (*.*)", &["*"]),
];

/// Builds a double-null-terminated UTF-16 filter string for `GetOpenFileNameW` / `GetSaveFileNameW`.
#[cfg(windows)]
pub fn file_dialog_filter_utf16() -> Vec<u16> {
    let mut out = Vec::new();
    for (label, exts) in FORMAT_PAIRS {
        let pattern = exts
            .iter()
            .map(|e| format!("*.{e}"))
            .collect::<Vec<_>>()
            .join(";");
        out.extend(label.encode_utf16());
        out.push(0);
        out.extend(pattern.encode_utf16());
        out.push(0);
    }
    out.push(0);
    out
}

pub fn format_display_name(path: Option<&Path>) -> &'static str {
    let Some(ext) = path.and_then(|p| p.extension()).and_then(|e| e.to_str()) else {
        return "Plain text";
    };
    match ext.to_ascii_lowercase().as_str() {
        "txt" => "Plain text",
        "md" | "markdown" => "Markdown",
        "json" => "JSON",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "csv" => "CSV",
        "xml" => "XML",
        "html" | "htm" => "HTML",
        "css" => "CSS",
        "js" | "mjs" | "cjs" => "JavaScript",
        "ts" | "tsx" => "TypeScript",
        "rs" => "Rust",
        "py" => "Python",
        "sql" => "SQL",
        "log" => "Log",
        "ini" | "cfg" | "conf" | "env" => "Config",
        "ps1" | "bat" | "cmd" | "sh" => "Script",
        _ => "Plain text",
    }
}

pub fn decode_text_bytes(bytes: &[u8]) -> Result<String, &'static str> {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Ok(String::from_utf8_lossy(&bytes[3..]).into_owned());
    }
    if bytes.starts_with(&[0xFF, 0xFE]) && bytes.len() >= 2 {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return Ok(String::from_utf16_lossy(&units));
    }
    if bytes.starts_with(&[0xFE, 0xFF]) && bytes.len() >= 2 {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return Ok(String::from_utf16_lossy(&units));
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return Ok(s.to_string());
    }
    if bytes.iter().take(4096).any(|&b| b == 0) {
        return Err("Binary files cannot be opened as plain text.");
    }
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

pub fn detect_crlf(raw: &str, default_crlf: bool) -> bool {
    if raw.contains("\r\n") {
        true
    } else if raw.contains('\n') {
        false
    } else {
        default_crlf
    }
}

pub fn normalize_to_crlf(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 64);
    let mut prev_cr = false;
    for ch in s.chars() {
        if ch == '\n' && !prev_cr {
            out.push('\r');
        }
        out.push(ch);
        prev_cr = ch == '\r';
    }
    out
}

pub fn normalize_to_lf(s: &str) -> String {
    s.replace("\r\n", "\n")
}

#[cfg(windows)]
pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
