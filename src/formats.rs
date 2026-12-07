use std::path::Path;

/// Builds a double-null-terminated UTF-16 filter string for `GetOpenFileNameW` / `GetSaveFileNameW`.
/// Plain Text (*.txt) is the primary default.
pub fn file_dialog_filter_utf16() -> Vec<u16> {
    let pairs: &[(&str, &str)] = &[
        ("Plain Text (*.txt)", "*.txt"),
        ("Markdown (*.md)", "*.md;*.markdown"),
        ("JSON (*.json)", "*.json"),
        ("YAML (*.yaml;*.yml)", "*.yaml;*.yml"),
        ("TOML (*.toml)", "*.toml"),
        ("CSV (*.csv)", "*.csv"),
        ("XML (*.xml)", "*.xml"),
        ("HTML (*.html;*.htm)", "*.html;*.htm"),
        ("CSS (*.css)", "*.css"),
        ("JavaScript (*.js)", "*.js;*.mjs;*.cjs"),
        ("TypeScript (*.ts;*.tsx)", "*.ts;*.tsx"),
        ("Rust (*.rs)", "*.rs"),
        ("Python (*.py)", "*.py"),
        ("SQL (*.sql)", "*.sql"),
        ("Log (*.log)", "*.log"),
        ("Config (*.ini;*.cfg;*.conf)", "*.ini;*.cfg;*.conf;*.env"),
        ("Script (*.ps1;*.bat;*.sh)", "*.ps1;*.bat;*.cmd;*.sh"),
        ("All Files (*.*)", "*.*"),
    ];

    let mut out = Vec::new();
    for (label, pattern) in pairs {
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

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
