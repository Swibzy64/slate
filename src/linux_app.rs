use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::fs;
use std::os::raw::{c_char, c_double, c_int, c_uint, c_ulong, c_void};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};

use crate::formats::{
    decode_text_bytes, detect_crlf, format_display_name, normalize_to_crlf, normalize_to_lf,
    FORMAT_PAIRS,
};

type GtkWidget = c_void;
type GObject = c_void;
type GClosureNotify = Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>;
type GCallback = *const c_void;

const GTK_WINDOW_TOPLEVEL: c_int = 0;
const GTK_ORIENTATION_HORIZONTAL: c_int = 0;
const GTK_ORIENTATION_VERTICAL: c_int = 1;
const GTK_PACK_END: c_int = 1;
const GTK_FILE_CHOOSER_ACTION_OPEN: c_int = 0;
const GTK_FILE_CHOOSER_ACTION_SAVE: c_int = 1;
const GTK_RESPONSE_ACCEPT: c_int = -3;
const GTK_RESPONSE_YES: c_int = -8;
const GTK_RESPONSE_NO: c_int = -9;
const GTK_RESPONSE_CANCEL: c_int = -6;
const GTK_WRAP_NONE: c_int = 0;
const GTK_WRAP_WORD_CHAR: c_int = 3;
const GTK_POLICY_AUTOMATIC: c_int = 1;
const GTK_PRINT_OPERATION_ACTION_PRINT_DIALOG: c_int = 0;
const GTK_DEST_DEFAULT_ALL: c_int = 7;
const GDK_ACTION_COPY: c_int = 2;
const GDK_CONTROL_MASK: c_uint = 1 << 2;
const GDK_SHIFT_MASK: c_uint = 1 << 0;
const GDK_MOD1_MASK: c_uint = 1 << 3;
const GDK_EVENT_PROPAGATE: c_int = 0;
const GDK_EVENT_STOP: c_int = 1;
const MAX_RECENT: usize = 10;

static LOGO_BYTES: &[u8] = include_bytes!("../assets/slate-logo.png");

const ACCENTS: &[(&str, &str)] = &[
    ("Mint", "#34d399"),
    ("Amber", "#f59e0b"),
    ("Ice Blue", "#38bdf8"),
    ("Violet", "#a78bfa"),
    ("Rose", "#fb7185"),
    ("Monochrome", "#eceef2"),
];

#[repr(C, align(8))]
struct GtkTextIter([u8; 128]);

impl Default for GtkTextIter {
    fn default() -> Self {
        Self([0u8; 128])
    }
}

#[repr(C)]
struct GtkTargetEntry {
    target: *const c_char,
    flags: c_uint,
    info: c_uint,
}

#[link(name = "gtk-3")]
extern "C" {
    fn gtk_init(argc: *mut c_int, argv: *mut *mut *mut c_char);
    fn gtk_main();
    fn gtk_main_quit();

    fn gtk_window_new(kind: c_int) -> *mut GtkWidget;
    fn gtk_window_set_title(win: *mut GtkWidget, title: *const c_char);
    fn gtk_window_set_default_size(win: *mut GtkWidget, w: c_int, h: c_int);
    fn gtk_window_set_keep_above(win: *mut GtkWidget, setting: c_int);
    fn gtk_window_set_transient_for(win: *mut GtkWidget, parent: *mut GtkWidget);
    fn gtk_window_set_modal(win: *mut GtkWidget, modal: c_int);

    fn gtk_box_new(orientation: c_int, spacing: c_int) -> *mut GtkWidget;
    fn gtk_box_pack_start(
        bx: *mut GtkWidget,
        child: *mut GtkWidget,
        expand: c_int,
        fill: c_int,
        padding: c_uint,
    );
    fn gtk_box_pack_end(
        bx: *mut GtkWidget,
        child: *mut GtkWidget,
        expand: c_int,
        fill: c_int,
        padding: c_uint,
    );
    fn gtk_container_add(container: *mut GtkWidget, widget: *mut GtkWidget);
    fn gtk_container_set_border_width(container: *mut GtkWidget, width: c_uint);

    fn gtk_notebook_new() -> *mut GtkWidget;
    fn gtk_notebook_set_scrollable(nb: *mut GtkWidget, scrollable: c_int);
    fn gtk_notebook_set_show_border(nb: *mut GtkWidget, show: c_int);
    fn gtk_notebook_append_page(
        nb: *mut GtkWidget,
        child: *mut GtkWidget,
        tab_label: *mut GtkWidget,
    ) -> c_int;
    fn gtk_notebook_set_tab_reorderable(nb: *mut GtkWidget, child: *mut GtkWidget, reorder: c_int);
    fn gtk_notebook_set_action_widget(nb: *mut GtkWidget, widget: *mut GtkWidget, pack_type: c_int);
    fn gtk_notebook_get_n_pages(nb: *mut GtkWidget) -> c_int;
    fn gtk_notebook_get_nth_page(nb: *mut GtkWidget, page_num: c_int) -> *mut GtkWidget;
    fn gtk_notebook_page_num(nb: *mut GtkWidget, child: *mut GtkWidget) -> c_int;
    fn gtk_notebook_get_current_page(nb: *mut GtkWidget) -> c_int;
    fn gtk_notebook_set_current_page(nb: *mut GtkWidget, page_num: c_int);
    fn gtk_notebook_remove_page(nb: *mut GtkWidget, page_num: c_int);

    fn gtk_scrolled_window_new(hadj: *mut c_void, vadj: *mut c_void) -> *mut GtkWidget;
    fn gtk_scrolled_window_set_policy(sw: *mut GtkWidget, h: c_int, v: c_int);

    fn gtk_text_view_new() -> *mut GtkWidget;
    fn gtk_text_view_get_buffer(tv: *mut GtkWidget) -> *mut c_void;
    fn gtk_text_view_set_wrap_mode(tv: *mut GtkWidget, wrap_mode: c_int);
    fn gtk_text_view_set_left_margin(tv: *mut GtkWidget, margin: c_int);
    fn gtk_text_view_set_right_margin(tv: *mut GtkWidget, margin: c_int);
    fn gtk_text_view_set_top_margin(tv: *mut GtkWidget, margin: c_int);

    fn gtk_text_buffer_set_text(buf: *mut c_void, text: *const c_char, len: c_int);
    fn gtk_text_buffer_get_start_iter(buf: *mut c_void, iter: *mut GtkTextIter);
    fn gtk_text_buffer_get_end_iter(buf: *mut c_void, iter: *mut GtkTextIter);
    fn gtk_text_buffer_get_text(
        buf: *mut c_void,
        start: *const GtkTextIter,
        end: *const GtkTextIter,
        include_hidden: c_int,
    ) -> *mut c_char;
    fn gtk_text_buffer_get_modified(buf: *mut c_void) -> c_int;
    fn gtk_text_buffer_set_modified(buf: *mut c_void, setting: c_int);
    fn gtk_text_buffer_get_insert(buf: *mut c_void) -> *mut c_void;
    fn gtk_text_buffer_get_iter_at_mark(buf: *mut c_void, iter: *mut GtkTextIter, mark: *mut c_void);
    fn gtk_text_buffer_get_char_count(buf: *mut c_void) -> c_int;
    fn gtk_text_buffer_select_range(
        buf: *mut c_void,
        ins: *const GtkTextIter,
        bound: *const GtkTextIter,
    );
    fn gtk_text_buffer_copy_clipboard(buf: *mut c_void, clipboard: *mut c_void);
    fn gtk_text_buffer_cut_clipboard(buf: *mut c_void, clipboard: *mut c_void, editable: c_int);
    fn gtk_text_buffer_paste_clipboard(
        buf: *mut c_void,
        clipboard: *mut c_void,
        override_loc: *const GtkTextIter,
        editable: c_int,
    );
    fn gtk_text_iter_get_line(iter: *const GtkTextIter) -> c_int;
    fn gtk_text_iter_get_line_offset(iter: *const GtkTextIter) -> c_int;

    fn gtk_button_new_with_label(label: *const c_char) -> *mut GtkWidget;
    fn gtk_button_set_label(btn: *mut GtkWidget, label: *const c_char);
    fn gtk_button_set_relief(btn: *mut GtkWidget, relief: c_int);
    fn gtk_label_new(str_ptr: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(lbl: *mut GtkWidget, str_ptr: *const c_char);
    fn gtk_label_set_xalign(lbl: *mut GtkWidget, xalign: f32);
    fn gtk_event_box_new() -> *mut GtkWidget;

    fn gtk_menu_bar_new() -> *mut GtkWidget;
    fn gtk_menu_new() -> *mut GtkWidget;
    fn gtk_menu_item_new_with_label(label: *const c_char) -> *mut GtkWidget;
    fn gtk_check_menu_item_new_with_label(label: *const c_char) -> *mut GtkWidget;
    fn gtk_check_menu_item_set_active(item: *mut GtkWidget, active: c_int);
    fn gtk_separator_menu_item_new() -> *mut GtkWidget;
    fn gtk_menu_item_set_submenu(item: *mut GtkWidget, submenu: *mut GtkWidget);
    fn gtk_menu_shell_append(shell: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_menu_popup_at_pointer(menu: *mut GtkWidget, trigger_event: *const c_void);

    fn gtk_widget_show_all(widget: *mut GtkWidget);
    fn gtk_widget_destroy(widget: *mut GtkWidget);
    fn gtk_widget_grab_focus(widget: *mut GtkWidget);
    fn gtk_widget_set_opacity(widget: *mut GtkWidget, opacity: c_double);
    fn gtk_widget_set_sensitive(widget: *mut GtkWidget, sensitive: c_int);
    fn gtk_widget_get_screen(widget: *mut GtkWidget) -> *mut c_void;
    fn gtk_widget_add_events(widget: *mut GtkWidget, events: c_int);

    fn gtk_css_provider_new() -> *mut c_void;
    fn gtk_css_provider_load_from_data(
        provider: *mut c_void,
        data: *const c_char,
        len: isize,
        err: *mut *mut c_void,
    ) -> c_int;
    fn gtk_style_context_add_provider_for_screen(
        screen: *mut c_void,
        provider: *mut c_void,
        priority: c_uint,
    );

    fn gtk_clipboard_get(selection: *mut c_void) -> *mut c_void;
    fn gtk_clipboard_set_text(cb: *mut c_void, text: *const c_char, len: c_int);

    fn gtk_file_chooser_native_new(
        title: *const c_char,
        parent: *mut GtkWidget,
        action: c_int,
        accept_label: *const c_char,
        cancel_label: *const c_char,
    ) -> *mut c_void;
    fn gtk_native_dialog_run(dialog: *mut c_void) -> c_int;
    fn gtk_file_chooser_get_filename(chooser: *mut c_void) -> *mut c_char;
    fn gtk_file_chooser_set_current_name(chooser: *mut c_void, name: *const c_char);
    fn gtk_file_chooser_set_do_overwrite_confirmation(chooser: *mut c_void, confirm: c_int);
    fn gtk_file_chooser_add_filter(chooser: *mut c_void, filter: *mut c_void);
    fn gtk_file_filter_new() -> *mut c_void;
    fn gtk_file_filter_set_name(filter: *mut c_void, name: *const c_char);
    fn gtk_file_filter_add_pattern(filter: *mut c_void, pattern: *const c_char);

    fn gtk_dialog_new() -> *mut GtkWidget;
    fn gtk_dialog_add_button(dialog: *mut GtkWidget, text: *const c_char, resp_id: c_int)
        -> *mut GtkWidget;
    fn gtk_dialog_get_content_area(dialog: *mut GtkWidget) -> *mut GtkWidget;
    fn gtk_dialog_run(dialog: *mut GtkWidget) -> c_int;

    fn gtk_drag_dest_set(
        widget: *mut GtkWidget,
        flags: c_int,
        targets: *const GtkTargetEntry,
        n_targets: c_int,
        actions: c_int,
    );
    fn gtk_selection_data_get_uris(selection_data: *const c_void) -> *mut *mut c_char;

    fn gtk_print_operation_new() -> *mut c_void;
    fn gtk_print_operation_run(
        op: *mut c_void,
        action: c_int,
        parent: *mut GtkWidget,
        err: *mut *mut c_void,
    ) -> c_int;
    fn gtk_print_operation_set_n_pages(op: *mut c_void, n_pages: c_int);
    fn gtk_print_context_create_pango_layout(ctx: *mut c_void) -> *mut c_void;
    fn gtk_print_context_get_cairo_context(ctx: *mut c_void) -> *mut c_void;
    fn gtk_print_context_get_width(ctx: *mut c_void) -> c_double;
    fn gtk_print_context_get_height(ctx: *mut c_void) -> c_double;
}

#[link(name = "gdk-3")]
extern "C" {
    fn gdk_atom_intern(name: *const c_char, only_if_exists: c_int) -> *mut c_void;
    fn gdk_event_get_button(event: *const c_void, button: *mut c_uint) -> c_int;
    fn gdk_event_get_keyval(event: *const c_void, keyval: *mut c_uint) -> c_int;
    fn gdk_event_get_state(event: *const c_void, state: *mut c_uint) -> c_int;
}

#[link(name = "gobject-2.0")]
extern "C" {
    fn g_signal_connect_data(
        instance: *mut GObject,
        detailed_signal: *const c_char,
        c_handler: GCallback,
        data: *mut c_void,
        destroy_data: GClosureNotify,
        connect_flags: c_int,
    ) -> c_ulong;
    fn g_object_unref(obj: *mut c_void);
}

#[link(name = "glib-2.0")]
extern "C" {
    fn g_free(mem: *mut c_void);
    fn g_strfreev(str_array: *mut *mut c_char);
    fn g_timeout_add(
        interval: c_uint,
        function: unsafe extern "C" fn(*mut c_void) -> c_int,
        data: *mut c_void,
    ) -> c_uint;
}

#[link(name = "pango-1.0")]
extern "C" {
    fn pango_layout_set_text(layout: *mut c_void, text: *const c_char, len: c_int);
    fn pango_layout_set_width(layout: *mut c_void, width: c_int);
    fn pango_layout_set_font_description(layout: *mut c_void, desc: *const c_void);
    fn pango_layout_get_line_count(layout: *mut c_void) -> c_int;
    fn pango_layout_get_line_readonly(layout: *mut c_void, line: c_int) -> *mut c_void;
    fn pango_font_description_from_string(str_ptr: *const c_char) -> *mut c_void;
    fn pango_font_description_free(desc: *mut c_void);
}

#[link(name = "pangocairo-1.0")]
extern "C" {
    fn pango_cairo_show_layout_line(cr: *mut c_void, line: *mut c_void);
}

#[link(name = "cairo")]
extern "C" {
    fn cairo_move_to(cr: *mut c_void, x: c_double, y: c_double);
    fn cairo_set_source_rgb(cr: *mut c_void, r: c_double, g: c_double, b: c_double);
}

fn cstr(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_else(|_| CString::new("").unwrap())
}

unsafe fn connect(obj: *mut c_void, sig: &str, cb: GCallback, data: *mut c_void) {
    let cs = cstr(sig);
    g_signal_connect_data(obj, cs.as_ptr(), cb, data, None, 0);
}

struct Tab {
    page: *mut GtkWidget, // GtkScrolledWindow
    tv: *mut GtkWidget,   // GtkTextView
    buf: *mut c_void,     // GtkTextBuffer
    tab_lbl: *mut GtkWidget,
    path: Option<PathBuf>,
    untitled_num: usize,
    dirty: bool,
    use_crlf: bool,
}

impl Tab {
    fn title(&self) -> String {
        let base = match &self.path {
            Some(p) => p
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Untitled")
                .to_string(),
            None => format!("Untitled-{}.txt", self.untitled_num),
        };
        if self.dirty {
            format!("• {base}")
        } else {
            base
        }
    }
}

struct PrintJob {
    lines_per_page: usize,
    pages: Vec<Vec<usize>>,
    text: String,
    pango_lines: Vec<*mut c_void>,
    layout: *mut c_void,
}

struct AppState {
    win: *mut GtkWidget,
    notebook: *mut GtkWidget,
    css_provider: *mut c_void,
    copy_all_btn: *mut GtkWidget,
    status_left: *mut GtkWidget,
    status_right: *mut GtkWidget,
    recent_menu_item: *mut GtkWidget,
    tabs: Vec<Tab>,
    next_untitled: usize,
    font_pt: i32,
    opacity: f64,
    word_wrap: bool,
    always_on_top: bool,
    accent_idx: usize,
    recent_files: Vec<PathBuf>,
    context_tab_page: *mut GtkWidget,
}

thread_local! {
    static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
    static PRINT_JOB: RefCell<Option<PrintJob>> = const { RefCell::new(None) };
}

fn config_dir() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("slate_recent.txt").exists() || dir.join("slate_settings.txt").exists() {
                return Some(dir.to_path_buf());
            }
        }
    }
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .map(|d| d.join("slate"))
}

fn portable_or_config(portable_name: &str, cfg_name: &str) -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join(portable_name);
            if p.exists() {
                return Some(p);
            }
        }
    }
    config_dir().map(|d| d.join(cfg_name))
}

fn load_recent_files() -> Vec<PathBuf> {
    let Some(p) = portable_or_config("slate_recent.txt", "recent.txt") else {
        return Vec::new();
    };
    fs::read_to_string(p)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .take(MAX_RECENT)
        .collect()
}

fn save_recent_files(list: &[PathBuf]) {
    let body: String = list
        .iter()
        .take(MAX_RECENT)
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if fs::write(dir.join("slate_recent.txt"), &body).is_ok() {
                return;
            }
        }
    }
    if let Some(dir) = config_dir() {
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join("recent.txt"), body);
    }
}

fn load_accent_idx() -> usize {
    portable_or_config("slate_settings.txt", "settings.txt")
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| s.trim().parse::<usize>().ok())
        .filter(|&i| i < ACCENTS.len())
        .unwrap_or(0)
}

fn save_accent_idx(idx: usize) {
    let body = idx.to_string();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if fs::write(dir.join("slate_settings.txt"), &body).is_ok() {
                return;
            }
        }
    }
    if let Some(dir) = config_dir() {
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join("settings.txt"), body);
    }
}

fn record_recent(state: &mut AppState, path: &Path) {
    let p = path.to_path_buf();
    state.recent_files.retain(|x| x != &p);
    state.recent_files.insert(0, p);
    state.recent_files.truncate(MAX_RECENT);
    save_recent_files(&state.recent_files);
}

fn desktop_entry_path() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join(".local/share/applications/slate.desktop"))
}

fn is_desktop_entry_enabled() -> bool {
    desktop_entry_path().map(|p| p.exists()).unwrap_or(false)
}

fn toggle_desktop_entry() {
    let Some(entry_path) = desktop_entry_path() else {
        return;
    };
    if entry_path.exists() {
        let _ = fs::remove_file(entry_path);
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if let Some(home) = std::env::var_os("HOME") {
        let icon_dir = PathBuf::from(home).join(".local/share/icons/hicolor/128x128/apps");
        let _ = fs::create_dir_all(&icon_dir);
        let icon_path = icon_dir.join("slate.png");
        let _ = fs::write(&icon_path, LOGO_BYTES);
        if let Some(parent) = entry_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let content = format!(
            "[Desktop Entry]\nType=Application\nName=Slate\nComment=Lightweight tabbed notepad\nExec=\"{}\" %F\nIcon={}\nTerminal=false\nCategories=Utility;TextEditor;\nMimeType=text/plain;\n",
            exe.display(),
            icon_path.display()
        );
        let _ = fs::write(entry_path, content);
    }
}

unsafe fn apply_css(state: &AppState) {
    let accent = ACCENTS.get(state.accent_idx).map(|a| a.1).unwrap_or("#34d399");
    let css = format!(
        r#"
window, .background {{ background-color: #14161b; color: #eceef2; }}
menubar, menu, .menubar {{ background-color: #14161b; color: #eceef2; border-bottom: 1px solid #2e323d; }}
menuitem:hover {{ background-color: #282b34; }}
notebook > header {{ background-color: #14161b; border-bottom: 1px solid #2e323d; }}
notebook > header tab {{
    background-color: #14161b;
    color: #9399a8;
    padding: 4px 10px;
    border-radius: 6px 6px 0 0;
    border-top: 2px solid transparent;
}}
notebook > header tab:checked {{
    background-color: #1c1e24;
    color: #eceef2;
    border-top: 2px solid {accent};
}}
notebook > header tab:hover {{ background-color: #282b34; }}
textview, textview text {{
    background-color: #1c1e24;
    color: #eceef2;
    font-family: monospace;
    font-size: {pt}pt;
    caret-color: {accent};
}}
button {{ background: transparent; color: #9399a8; border: none; padding: 2px 8px; border-radius: 5px; }}
button:hover {{ background-color: #282b34; color: #eceef2; }}
.accent-text {{ color: {accent}; }}
.statusbar {{ background-color: #14161b; color: #9399a8; border-top: 1px solid #2e323d; padding: 3px 12px; font-size: 9.5pt; }}
"#,
        pt = state.font_pt
    );
    let c_css = cstr(&css);
    gtk_css_provider_load_from_data(state.css_provider, c_css.as_ptr(), -1, null_mut());
}

unsafe fn read_buffer(buf: *mut c_void) -> String {
    let mut start = GtkTextIter::default();
    let mut end = GtkTextIter::default();
    gtk_text_buffer_get_start_iter(buf, &mut start);
    gtk_text_buffer_get_end_iter(buf, &mut end);
    let ptr = gtk_text_buffer_get_text(buf, &start, &end, 1);
    if ptr.is_null() {
        return String::new();
    }
    let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
    g_free(ptr as *mut c_void);
    s
}

unsafe fn active_tab_index(state: &AppState) -> Option<usize> {
    let cur = gtk_notebook_get_current_page(state.notebook);
    if cur < 0 {
        return None;
    }
    let page = gtk_notebook_get_nth_page(state.notebook, cur);
    state.tabs.iter().position(|t| t.page == page)
}

unsafe fn refresh_tab_order(state: &mut AppState) {
    let n = gtk_notebook_get_n_pages(state.notebook);
    let mut ordered = Vec::with_capacity(state.tabs.len());
    for i in 0..n {
        let page = gtk_notebook_get_nth_page(state.notebook, i);
        if let Some(pos) = state.tabs.iter().position(|t| t.page == page) {
            ordered.push(state.tabs.remove(pos));
        }
    }
    ordered.append(&mut state.tabs);
    state.tabs = ordered;
}

unsafe fn update_status_bar(state: &AppState) {
    let Some(idx) = active_tab_index(state) else {
        return;
    };
    let tab = &state.tabs[idx];
    let mark = gtk_text_buffer_get_insert(tab.buf);
    let mut iter = GtkTextIter::default();
    gtk_text_buffer_get_iter_at_mark(tab.buf, &mut iter, mark);
    let ln = gtk_text_iter_get_line(&iter) + 1;
    let col = gtk_text_iter_get_line_offset(&iter) + 1;
    let chars = gtk_text_buffer_get_char_count(tab.buf);
    let fmt = format_display_name(tab.path.as_deref());
    let left = cstr(&format!("Ln {ln}, Col {col}     {chars} characters     {fmt}"));
    gtk_label_set_text(state.status_left, left.as_ptr());

    let pct = (state.opacity * 100.0).round() as i32;
    let eol = if tab.use_crlf { "Windows (CRLF)" } else { "Unix (LF)" };
    let pin = if state.always_on_top { "PIN  ·  " } else { "" };
    let right = cstr(&format!("{pin}{pct}%     {eol}     UTF-8"));
    gtk_label_set_text(state.status_right, right.as_ptr());
}

unsafe fn ask_yes_no(parent: *mut GtkWidget, title: &str, text: &str) -> bool {
    let d = gtk_dialog_new();
    gtk_window_set_title(d, cstr(title).as_ptr());
    gtk_window_set_transient_for(d, parent);
    gtk_window_set_modal(d, 1);
    gtk_dialog_add_button(d, cstr("Yes").as_ptr(), GTK_RESPONSE_YES);
    gtk_dialog_add_button(d, cstr("No").as_ptr(), GTK_RESPONSE_NO);
    let area = gtk_dialog_get_content_area(d);
    let lbl = gtk_label_new(cstr(text).as_ptr());
    gtk_container_set_border_width(area, 16);
    gtk_box_pack_start(area, lbl, 1, 1, 6);
    gtk_widget_show_all(d);
    let res = gtk_dialog_run(d);
    gtk_widget_destroy(d);
    res == GTK_RESPONSE_YES
}

unsafe fn ask_save_discard_cancel(parent: *mut GtkWidget, name: &str) -> c_int {
    let d = gtk_dialog_new();
    gtk_window_set_title(d, cstr("Slate").as_ptr());
    gtk_window_set_transient_for(d, parent);
    gtk_window_set_modal(d, 1);
    gtk_dialog_add_button(d, cstr("Save").as_ptr(), GTK_RESPONSE_YES);
    gtk_dialog_add_button(d, cstr("Don't Save").as_ptr(), GTK_RESPONSE_NO);
    gtk_dialog_add_button(d, cstr("Cancel").as_ptr(), GTK_RESPONSE_CANCEL);
    let area = gtk_dialog_get_content_area(d);
    let lbl = gtk_label_new(cstr(&format!("Save changes to {name}?")).as_ptr());
    gtk_container_set_border_width(area, 16);
    gtk_box_pack_start(area, lbl, 1, 1, 6);
    gtk_widget_show_all(d);
    let res = gtk_dialog_run(d);
    gtk_widget_destroy(d);
    res
}

unsafe fn show_error_dialog(parent: *mut GtkWidget, text: &str) {
    let d = gtk_dialog_new();
    gtk_window_set_title(d, cstr("Slate").as_ptr());
    gtk_window_set_transient_for(d, parent);
    gtk_window_set_modal(d, 1);
    gtk_dialog_add_button(d, cstr("OK").as_ptr(), GTK_RESPONSE_YES);
    let area = gtk_dialog_get_content_area(d);
    let lbl = gtk_label_new(cstr(text).as_ptr());
    gtk_container_set_border_width(area, 16);
    gtk_box_pack_start(area, lbl, 1, 1, 6);
    gtk_widget_show_all(d);
    gtk_dialog_run(d);
    gtk_widget_destroy(d);
}

unsafe fn add_filters(chooser: *mut c_void) {
    for (name, exts) in FORMAT_PAIRS {
        let f = gtk_file_filter_new();
        gtk_file_filter_set_name(f, cstr(name).as_ptr());
        for ext in *exts {
            gtk_file_filter_add_pattern(f, cstr(&format!("*.{ext}")).as_ptr());
        }
        gtk_file_chooser_add_filter(chooser, f);
    }
}

unsafe fn add_tab(
    state: &mut AppState,
    path: Option<PathBuf>,
    content: Option<&str>,
    use_crlf: bool,
) {
    let sw = gtk_scrolled_window_new(null_mut(), null_mut());
    gtk_scrolled_window_set_policy(sw, GTK_POLICY_AUTOMATIC, GTK_POLICY_AUTOMATIC);

    let tv = gtk_text_view_new();
    gtk_text_view_set_wrap_mode(
        tv,
        if state.word_wrap { GTK_WRAP_WORD_CHAR } else { GTK_WRAP_NONE },
    );
    gtk_text_view_set_left_margin(tv, 14);
    gtk_text_view_set_right_margin(tv, 14);
    gtk_text_view_set_top_margin(tv, 10);
    gtk_container_add(sw, tv);

    let buf = gtk_text_view_get_buffer(tv);
    if let Some(txt) = content {
        let cs = cstr(txt);
        gtk_text_buffer_set_text(buf, cs.as_ptr(), cs.as_bytes().len() as c_int);
    }
    gtk_text_buffer_set_modified(buf, 0);

    let untitled_num = if path.is_none() {
        let n = state.next_untitled;
        state.next_untitled += 1;
        n
    } else {
        0
    };

    let tab = Tab {
        page: sw,
        tv,
        buf,
        tab_lbl: null_mut(),
        path,
        untitled_num,
        dirty: false,
        use_crlf,
    };
    let label_text = tab.title();

    // Tab header: [EventBox(Label)] [x button]
    let tab_box = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
    let ev = gtk_event_box_new();
    let lbl = gtk_label_new(cstr(&label_text).as_ptr());
    gtk_container_add(ev, lbl);
    let close_btn = gtk_button_new_with_label(cstr("×").as_ptr());
    gtk_button_set_relief(close_btn, 2 /* GTK_RELIEF_NONE */);
    gtk_box_pack_start(tab_box, ev, 1, 1, 0);
    gtk_box_pack_start(tab_box, close_btn, 0, 0, 0);
    gtk_widget_show_all(tab_box);

    let mut t = tab;
    t.tab_lbl = lbl;
    state.tabs.push(t);

    let page_idx = gtk_notebook_append_page(state.notebook, sw, tab_box);
    gtk_notebook_set_tab_reorderable(state.notebook, sw, 1);
    gtk_widget_show_all(sw);
    gtk_notebook_set_current_page(state.notebook, page_idx);
    gtk_widget_grab_focus(tv);

    connect(buf, "changed", on_buffer_changed as *const c_void, sw);
    connect(buf, "mark-set", on_mark_set as *const c_void, sw);
    connect(close_btn, "clicked", on_tab_close_clicked as *const c_void, sw);
    gtk_widget_add_events(ev, 1 << 8 /* GDK_BUTTON_PRESS_MASK */);
    connect(ev, "button-press-event", on_tab_button_press as *const c_void, sw);
    let uri_target_str = cstr("text/uri-list");
    let uri_target = GtkTargetEntry {
        target: uri_target_str.as_ptr(),
        flags: 0,
        info: 0,
    };
    gtk_drag_dest_set(tv, GTK_DEST_DEFAULT_ALL, &uri_target, 1, GDK_ACTION_COPY);
    connect(tv, "drag-data-received", on_drag_data as *const c_void, null_mut());
}

unsafe fn save_tab_by_page(state: &mut AppState, page: *mut GtkWidget, save_as: bool) -> bool {
    let Some(idx) = state.tabs.iter().position(|t| t.page == page) else {
        return false;
    };

    let target_path = if !save_as && state.tabs[idx].path.is_some() {
        state.tabs[idx].path.clone()
    } else {
        let chooser = gtk_file_chooser_native_new(
            cstr("Save As").as_ptr(),
            state.win,
            GTK_FILE_CHOOSER_ACTION_SAVE,
            cstr("Save").as_ptr(),
            cstr("Cancel").as_ptr(),
        );
        gtk_file_chooser_set_do_overwrite_confirmation(chooser, 1);
        let default_name = state.tabs[idx].title().trim_start_matches("• ").to_string();
        gtk_file_chooser_set_current_name(chooser, cstr(&default_name).as_ptr());
        add_filters(chooser);
        let res = gtk_native_dialog_run(chooser);
        let chosen = if res == GTK_RESPONSE_ACCEPT {
            let ptr = gtk_file_chooser_get_filename(chooser);
            if !ptr.is_null() {
                let p = PathBuf::from(CStr::from_ptr(ptr).to_string_lossy().into_owned());
                g_free(ptr as *mut c_void);
                Some(p)
            } else {
                None
            }
        } else {
            None
        };
        g_object_unref(chooser);
        chosen
    };

    let Some(path) = target_path else {
        return false;
    };

    let raw = read_buffer(state.tabs[idx].buf);
    let out = if state.tabs[idx].use_crlf {
        normalize_to_crlf(&raw)
    } else {
        normalize_to_lf(&raw)
    };
    match fs::write(&path, out.as_bytes()) {
        Ok(()) => {
            record_recent(state, &path);
            let tab = &mut state.tabs[idx];
            tab.path = Some(path);
            tab.dirty = false;
            gtk_text_buffer_set_modified(tab.buf, 0);
            gtk_label_set_text(tab.tab_lbl, cstr(&tab.title()).as_ptr());
            update_status_bar(state);
            rebuild_recent_submenu(state);
            true
        }
        Err(err) => {
            show_error_dialog(state.win, &format!("Could not save file:\n{err}"));
            false
        }
    }
}

unsafe fn open_path(state: &mut AppState, path: PathBuf) {
    if let Some(idx) = state.tabs.iter().position(|t| t.path.as_ref() == Some(&path)) {
        let page_num = gtk_notebook_page_num(state.notebook, state.tabs[idx].page);
        if page_num >= 0 {
            gtk_notebook_set_current_page(state.notebook, page_num);
        }
        return;
    }

    match fs::read(&path) {
        Ok(bytes) => match decode_text_bytes(&bytes) {
            Ok(raw) => {
                record_recent(state, &path);
                let use_crlf = detect_crlf(&raw, false);
                let lf = normalize_to_lf(&raw);
                let reuse_empty = state.tabs.len() == 1
                    && state.tabs[0].path.is_none()
                    && !state.tabs[0].dirty
                    && gtk_text_buffer_get_char_count(state.tabs[0].buf) == 0;
                if reuse_empty {
                    let cs = cstr(&lf);
                    gtk_text_buffer_set_text(state.tabs[0].buf, cs.as_ptr(), cs.as_bytes().len() as c_int);
                    gtk_text_buffer_set_modified(state.tabs[0].buf, 0);
                    state.tabs[0].path = Some(path);
                    state.tabs[0].dirty = false;
                    state.tabs[0].use_crlf = use_crlf;
                    let title = state.tabs[0].title();
                    gtk_label_set_text(state.tabs[0].tab_lbl, cstr(&title).as_ptr());
                    update_status_bar(state);
                } else {
                    add_tab(state, Some(path), Some(&lf), use_crlf);
                }
                rebuild_recent_submenu(state);
            }
            Err(reason) => show_error_dialog(state.win, &format!("Could not open file:\n{reason}")),
        },
        Err(err) => show_error_dialog(state.win, &format!("Could not open file:\n{err}")),
    }
}

unsafe fn open_file_dialog(state: &mut AppState) {
    let chooser = gtk_file_chooser_native_new(
        cstr("Open File").as_ptr(),
        state.win,
        GTK_FILE_CHOOSER_ACTION_OPEN,
        cstr("Open").as_ptr(),
        cstr("Cancel").as_ptr(),
    );
    add_filters(chooser);
    let res = gtk_native_dialog_run(chooser);
    let chosen = if res == GTK_RESPONSE_ACCEPT {
        let ptr = gtk_file_chooser_get_filename(chooser);
        if !ptr.is_null() {
            let p = PathBuf::from(CStr::from_ptr(ptr).to_string_lossy().into_owned());
            g_free(ptr as *mut c_void);
            Some(p)
        } else {
            None
        }
    } else {
        None
    };
    g_object_unref(chooser);
    if let Some(p) = chosen {
        open_path(state, p);
    }
}

unsafe fn confirm_and_close_page(state: &mut AppState, page: *mut GtkWidget) -> bool {
    let Some(idx) = state.tabs.iter().position(|t| t.page == page) else {
        return true;
    };

    if state.tabs.len() == 1 {
        if !ask_yes_no(state.win, "Slate", "Close the last tab and exit Slate?") {
            return false;
        }
    }

    if state.tabs[idx].dirty {
        let name = state.tabs[idx].title().trim_start_matches("• ").to_string();
        let res = ask_save_discard_cancel(state.win, &name);
        if res == GTK_RESPONSE_CANCEL || res < -10 {
            return false;
        }
        if res == GTK_RESPONSE_YES && !save_tab_by_page(state, page, false) {
            return false;
        }
    }

    let Some(idx) = state.tabs.iter().position(|t| t.page == page) else {
        return true;
    };
    state.tabs.remove(idx);
    let page_num = gtk_notebook_page_num(state.notebook, page);
    if page_num >= 0 {
        gtk_notebook_remove_page(state.notebook, page_num);
    }

    if state.tabs.is_empty() {
        gtk_main_quit();
    } else {
        update_status_bar(state);
    }
    true
}

unsafe fn rebuild_recent_submenu(state: &AppState) {
    let sub = gtk_menu_new();
    if state.recent_files.is_empty() {
        let empty = gtk_menu_item_new_with_label(cstr("(Empty)").as_ptr());
        gtk_widget_set_sensitive(empty, 0);
        gtk_menu_shell_append(sub, empty);
    } else {
        for (i, p) in state.recent_files.iter().take(MAX_RECENT).enumerate() {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("Untitled");
            let parent = p.parent().and_then(|d| d.to_str()).unwrap_or("");
            let item = gtk_menu_item_new_with_label(cstr(&format!("{name}  ({parent})")).as_ptr());
            connect(item, "activate", on_open_recent as *const c_void, i as *mut c_void);
            gtk_menu_shell_append(sub, item);
        }
        gtk_menu_shell_append(sub, gtk_separator_menu_item_new());
        let clr = gtk_menu_item_new_with_label(cstr("Clear recent").as_ptr());
        connect(clr, "activate", on_clear_recent as *const c_void, null_mut());
        gtk_menu_shell_append(sub, clr);
    }
    gtk_widget_show_all(sub);
    gtk_menu_item_set_submenu(state.recent_menu_item, sub);
}

unsafe fn copy_all_active(state: &mut AppState) {
    let Some(idx) = active_tab_index(state) else {
        return;
    };
    let text = read_buffer(state.tabs[idx].buf);
    if text.is_empty() {
        return;
    }
    let atom = gdk_atom_intern(cstr("CLIPBOARD").as_ptr(), 0);
    let cb = gtk_clipboard_get(atom);
    let cs = cstr(&text);
    gtk_clipboard_set_text(cb, cs.as_ptr(), cs.as_bytes().len() as c_int);

    gtk_button_set_label(state.copy_all_btn, cstr("Copied!").as_ptr());
    g_timeout_add(1500, on_copy_toast_timeout, null_mut());
}

unsafe fn print_active(state: &AppState) {
    let Some(idx) = active_tab_index(state) else {
        return;
    };
    let text = read_buffer(state.tabs[idx].buf);
    let op = gtk_print_operation_new();
    PRINT_JOB.with(|pj| {
        *pj.borrow_mut() = Some(PrintJob {
            lines_per_page: 50,
            pages: Vec::new(),
            text,
            pango_lines: Vec::new(),
            layout: null_mut(),
        });
    });
    connect(op, "begin-print", on_begin_print as *const c_void, null_mut());
    connect(op, "draw-page", on_draw_page as *const c_void, null_mut());
    gtk_print_operation_run(op, GTK_PRINT_OPERATION_ACTION_PRINT_DIALOG, state.win, null_mut());
    PRINT_JOB.with(|pj| {
        if let Some(job) = pj.borrow_mut().take() {
            if !job.layout.is_null() {
                g_object_unref(job.layout);
            }
        }
    });
    g_object_unref(op);
}

unsafe extern "C" fn on_begin_print(op: *mut c_void, ctx: *mut c_void, _data: *mut c_void) {
    PRINT_JOB.with(|pj| {
        let mut guard = pj.borrow_mut();
        let Some(job) = guard.as_mut() else { return; };
        let layout = gtk_print_context_create_pango_layout(ctx);
        let desc = pango_font_description_from_string(cstr("Monospace 10").as_ptr());
        pango_layout_set_font_description(layout, desc);
        pango_font_description_free(desc);
        let w_pango = (gtk_print_context_get_width(ctx) * 1024.0) as c_int;
        pango_layout_set_width(layout, w_pango);
        let cs = cstr(&job.text);
        pango_layout_set_text(layout, cs.as_ptr(), cs.as_bytes().len() as c_int);
        let total_lines = pango_layout_get_line_count(layout).max(1) as usize;
        let line_h = 14.5;
        let per_page = ((gtk_print_context_get_height(ctx) / line_h).floor() as usize).max(1);
        job.lines_per_page = per_page;
        job.layout = layout;
        job.pango_lines = (0..total_lines)
            .map(|i| pango_layout_get_line_readonly(layout, i as c_int))
            .collect();
        job.pages = (0..total_lines)
            .collect::<Vec<_>>()
            .chunks(per_page)
            .map(|c| c.to_vec())
            .collect();
        if job.pages.is_empty() {
            job.pages.push(Vec::new());
        }
        gtk_print_operation_set_n_pages(op, job.pages.len() as c_int);
    });
}

unsafe extern "C" fn on_draw_page(
    _op: *mut c_void,
    ctx: *mut c_void,
    page_nr: c_int,
    _data: *mut c_void,
) {
    PRINT_JOB.with(|pj| {
        let guard = pj.borrow();
        let Some(job) = guard.as_ref() else { return; };
        let cr = gtk_print_context_get_cairo_context(ctx);
        cairo_set_source_rgb(cr, 0.0, 0.0, 0.0);
        if let Some(lines) = job.pages.get(page_nr as usize) {
            let mut y = 14.0;
            for &idx in lines {
                if let Some(&pl) = job.pango_lines.get(idx) {
                    cairo_move_to(cr, 0.0, y);
                    pango_cairo_show_layout_line(cr, pl);
                }
                y += 14.5;
            }
        }
    });
}

unsafe extern "C" fn on_copy_toast_timeout(_data: *mut c_void) -> c_int {
    APP.with(|a| {
        if let Some(state) = a.borrow().as_ref() {
            gtk_button_set_label(state.copy_all_btn, cstr("Copy all").as_ptr());
        }
    });
    0
}

unsafe extern "C" fn on_buffer_changed(buf: *mut c_void, page: *mut GtkWidget) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            if let Some(idx) = state.tabs.iter().position(|t| t.page == page) {
                let empty_untitled = state.tabs[idx].path.is_none()
                    && gtk_text_buffer_get_char_count(buf) == 0;
                let dirty = if empty_untitled {
                    gtk_text_buffer_set_modified(buf, 0);
                    false
                } else {
                    gtk_text_buffer_get_modified(buf) != 0
                };
                if state.tabs[idx].dirty != dirty {
                    state.tabs[idx].dirty = dirty;
                    let title = state.tabs[idx].title();
                    gtk_label_set_text(state.tabs[idx].tab_lbl, cstr(&title).as_ptr());
                }
            }
            update_status_bar(state);
        }
    });
}

unsafe extern "C" fn on_mark_set(
    _buf: *mut c_void,
    _loc: *const GtkTextIter,
    _mark: *mut c_void,
    _page: *mut GtkWidget,
) {
    APP.with(|a| {
        if let Some(state) = a.borrow().as_ref() {
            update_status_bar(state);
        }
    });
}

unsafe extern "C" fn on_switch_page(
    _nb: *mut GtkWidget,
    _page: *mut GtkWidget,
    _num: c_uint,
    _data: *mut c_void,
) {
    APP.with(|a| {
        if let Some(state) = a.borrow().as_ref() {
            update_status_bar(state);
        }
    });
}

unsafe extern "C" fn on_page_reordered(
    _nb: *mut GtkWidget,
    _child: *mut GtkWidget,
    _num: c_uint,
    _data: *mut c_void,
) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            refresh_tab_order(state);
        }
    });
}

unsafe extern "C" fn on_tab_close_clicked(_btn: *mut GtkWidget, page: *mut GtkWidget) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            confirm_and_close_page(state, page);
        }
    });
}

unsafe extern "C" fn on_tab_button_press(
    _ev: *mut GtkWidget,
    event: *const c_void,
    page: *mut GtkWidget,
) -> c_int {
    let mut btn: c_uint = 0;
    gdk_event_get_button(event, &mut btn);
    if btn == 2 {
        APP.with(|a| {
            if let Some(state) = a.borrow_mut().as_mut() {
                confirm_and_close_page(state, page);
            }
        });
        return GDK_EVENT_STOP;
    }
    if btn == 3 {
        APP.with(|a| {
            if let Some(state) = a.borrow_mut().as_mut() {
                let Some(idx) = state.tabs.iter().position(|t| t.page == page) else {
                    return;
                };
                state.context_tab_page = page;
                let menu = gtk_menu_new();
                let m_close = gtk_menu_item_new_with_label(cstr("Close").as_ptr());
                let m_others = gtk_menu_item_new_with_label(cstr("Close others").as_ptr());
                let m_right = gtk_menu_item_new_with_label(cstr("Close tabs to the right").as_ptr());
                let m_copy_path = gtk_menu_item_new_with_label(cstr("Copy file path").as_ptr());
                let m_folder = gtk_menu_item_new_with_label(cstr("Open containing folder").as_ptr());

                if state.tabs.len() <= 1 {
                    gtk_widget_set_sensitive(m_others, 0);
                }
                if idx + 1 >= state.tabs.len() {
                    gtk_widget_set_sensitive(m_right, 0);
                }
                if state.tabs[idx].path.is_none() {
                    gtk_widget_set_sensitive(m_copy_path, 0);
                    gtk_widget_set_sensitive(m_folder, 0);
                }

                connect(m_close, "activate", on_ctx_close as *const c_void, null_mut());
                connect(m_others, "activate", on_ctx_close_others as *const c_void, null_mut());
                connect(m_right, "activate", on_ctx_close_right as *const c_void, null_mut());
                connect(m_copy_path, "activate", on_ctx_copy_path as *const c_void, null_mut());
                connect(m_folder, "activate", on_ctx_open_folder as *const c_void, null_mut());

                gtk_menu_shell_append(menu, m_close);
                gtk_menu_shell_append(menu, m_others);
                gtk_menu_shell_append(menu, m_right);
                gtk_menu_shell_append(menu, gtk_separator_menu_item_new());
                gtk_menu_shell_append(menu, m_copy_path);
                gtk_menu_shell_append(menu, m_folder);
                gtk_widget_show_all(menu);
                gtk_menu_popup_at_pointer(menu, event);
            }
        });
        return GDK_EVENT_STOP;
    }
    GDK_EVENT_PROPAGATE
}

unsafe extern "C" fn on_ctx_close(_m: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            let page = state.context_tab_page;
            confirm_and_close_page(state, page);
        }
    });
}

unsafe extern "C" fn on_ctx_close_others(_m: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            let keep = state.context_tab_page;
            loop {
                let next = state.tabs.iter().find(|t| t.page != keep).map(|t| t.page);
                let Some(p) = next else { break; };
                if !confirm_and_close_page(state, p) {
                    break;
                }
            }
        }
    });
}

unsafe extern "C" fn on_ctx_close_right(_m: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            let keep = state.context_tab_page;
            while let Some(pos) = state.tabs.iter().position(|t| t.page == keep) {
                if pos + 1 >= state.tabs.len() {
                    break;
                }
                let p = state.tabs[pos + 1].page;
                if !confirm_and_close_page(state, p) {
                    break;
                }
            }
        }
    });
}

unsafe extern "C" fn on_ctx_copy_path(_m: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow().as_ref() {
            if let Some(path) = state
                .tabs
                .iter()
                .find(|t| t.page == state.context_tab_page)
                .and_then(|t| t.path.as_ref())
            {
                let atom = gdk_atom_intern(cstr("CLIPBOARD").as_ptr(), 0);
                let cb = gtk_clipboard_get(atom);
                let cs = cstr(&path.to_string_lossy());
                gtk_clipboard_set_text(cb, cs.as_ptr(), cs.as_bytes().len() as c_int);
            }
        }
    });
}

unsafe extern "C" fn on_ctx_open_folder(_m: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow().as_ref() {
            if let Some(parent) = state
                .tabs
                .iter()
                .find(|t| t.page == state.context_tab_page)
                .and_then(|t| t.path.as_ref())
                .and_then(|p| p.parent())
            {
                let _ = Command::new("xdg-open").arg(parent).spawn();
            }
        }
    });
}

unsafe extern "C" fn on_new_tab(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            add_tab(state, None, None, false);
        }
    });
}

unsafe extern "C" fn on_open(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            open_file_dialog(state);
        }
    });
}

unsafe extern "C" fn on_save(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            if let Some(idx) = active_tab_index(state) {
                let page = state.tabs[idx].page;
                save_tab_by_page(state, page, false);
            }
        }
    });
}

unsafe extern "C" fn on_save_as(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            if let Some(idx) = active_tab_index(state) {
                let page = state.tabs[idx].page;
                save_tab_by_page(state, page, true);
            }
        }
    });
}

unsafe extern "C" fn on_print(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow().as_ref() {
            print_active(state);
        }
    });
}

unsafe extern "C" fn on_close_active_tab(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            if let Some(idx) = active_tab_index(state) {
                let page = state.tabs[idx].page;
                confirm_and_close_page(state, page);
            }
        }
    });
}

unsafe extern "C" fn on_exit(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            while let Some(page) = state.tabs.iter().find(|t| t.dirty).map(|t| t.page) {
                let name = state
                    .tabs
                    .iter()
                    .find(|t| t.page == page)
                    .map(|t| t.title().trim_start_matches("• ").to_string())
                    .unwrap_or_default();
                let res = ask_save_discard_cancel(state.win, &name);
                if res == GTK_RESPONSE_CANCEL || res < -10 {
                    return;
                }
                if res == GTK_RESPONSE_YES && !save_tab_by_page(state, page, false) {
                    return;
                }
                if let Some(idx) = state.tabs.iter().position(|t| t.page == page) {
                    state.tabs[idx].dirty = false;
                }
            }
            gtk_main_quit();
        }
    });
}

unsafe extern "C" fn on_delete_event(
    _win: *mut GtkWidget,
    _ev: *const c_void,
    _d: *mut c_void,
) -> c_int {
    let mut allow = true;
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            while let Some(page) = state.tabs.iter().find(|t| t.dirty).map(|t| t.page) {
                let name = state
                    .tabs
                    .iter()
                    .find(|t| t.page == page)
                    .map(|t| t.title().trim_start_matches("• ").to_string())
                    .unwrap_or_default();
                let res = ask_save_discard_cancel(state.win, &name);
                if res == GTK_RESPONSE_CANCEL || res < -10 {
                    allow = false;
                    return;
                }
                if res == GTK_RESPONSE_YES && !save_tab_by_page(state, page, false) {
                    allow = false;
                    return;
                }
                if let Some(idx) = state.tabs.iter().position(|t| t.page == page) {
                    state.tabs[idx].dirty = false;
                }
            }
        }
    });
    if allow {
        gtk_main_quit();
        GDK_EVENT_PROPAGATE
    } else {
        GDK_EVENT_STOP
    }
}

unsafe extern "C" fn on_cut(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow().as_ref() {
            if let Some(idx) = active_tab_index(state) {
                let cb = gtk_clipboard_get(gdk_atom_intern(cstr("CLIPBOARD").as_ptr(), 0));
                gtk_text_buffer_cut_clipboard(state.tabs[idx].buf, cb, 1);
            }
        }
    });
}

unsafe extern "C" fn on_copy(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow().as_ref() {
            if let Some(idx) = active_tab_index(state) {
                let cb = gtk_clipboard_get(gdk_atom_intern(cstr("CLIPBOARD").as_ptr(), 0));
                gtk_text_buffer_copy_clipboard(state.tabs[idx].buf, cb);
            }
        }
    });
}

unsafe extern "C" fn on_paste(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow().as_ref() {
            if let Some(idx) = active_tab_index(state) {
                let cb = gtk_clipboard_get(gdk_atom_intern(cstr("CLIPBOARD").as_ptr(), 0));
                gtk_text_buffer_paste_clipboard(state.tabs[idx].buf, cb, null(), 1);
            }
        }
    });
}

unsafe extern "C" fn on_select_all(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow().as_ref() {
            if let Some(idx) = active_tab_index(state) {
                let mut start = GtkTextIter::default();
                let mut end = GtkTextIter::default();
                gtk_text_buffer_get_start_iter(state.tabs[idx].buf, &mut start);
                gtk_text_buffer_get_end_iter(state.tabs[idx].buf, &mut end);
                gtk_text_buffer_select_range(state.tabs[idx].buf, &start, &end);
            }
        }
    });
}

unsafe extern "C" fn on_copy_all(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            copy_all_active(state);
        }
    });
}

unsafe extern "C" fn on_zoom_in(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            state.font_pt = (state.font_pt + 1).min(28);
            apply_css(state);
        }
    });
}

unsafe extern "C" fn on_zoom_out(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            state.font_pt = (state.font_pt - 1).max(7);
            apply_css(state);
        }
    });
}

unsafe extern "C" fn on_zoom_reset(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            state.font_pt = 11;
            apply_css(state);
        }
    });
}

unsafe extern "C" fn on_alpha_up(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            state.opacity = (state.opacity + 0.06).min(1.0);
            gtk_widget_set_opacity(state.win, state.opacity);
            update_status_bar(state);
        }
    });
}

unsafe extern "C" fn on_alpha_down(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            state.opacity = (state.opacity - 0.06).max(0.25);
            gtk_widget_set_opacity(state.win, state.opacity);
            update_status_bar(state);
        }
    });
}

unsafe extern "C" fn on_toggle_wrap(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            state.word_wrap = !state.word_wrap;
            let mode = if state.word_wrap { GTK_WRAP_WORD_CHAR } else { GTK_WRAP_NONE };
            for tab in &state.tabs {
                gtk_text_view_set_wrap_mode(tab.tv, mode);
            }
        }
    });
}

unsafe extern "C" fn on_toggle_pin(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            state.always_on_top = !state.always_on_top;
            gtk_window_set_keep_above(state.win, if state.always_on_top { 1 } else { 0 });
            update_status_bar(state);
        }
    });
}

unsafe extern "C" fn on_toggle_eol(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            if let Some(idx) = active_tab_index(state) {
                state.tabs[idx].use_crlf = !state.tabs[idx].use_crlf;
                update_status_bar(state);
            }
        }
    });
}

unsafe extern "C" fn on_status_click(_w: *mut GtkWidget, _ev: *const c_void, _d: *mut c_void) -> c_int {
    on_toggle_eol(null_mut(), null_mut());
    GDK_EVENT_STOP
}

unsafe extern "C" fn on_toggle_launcher(_w: *mut GtkWidget, _d: *mut c_void) {
    toggle_desktop_entry();
}

unsafe extern "C" fn on_set_accent(_w: *mut GtkWidget, data: *mut c_void) {
    let idx = data as usize;
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            if idx < ACCENTS.len() {
                state.accent_idx = idx;
                save_accent_idx(idx);
                apply_css(state);
            }
        }
    });
}

unsafe extern "C" fn on_open_recent(_w: *mut GtkWidget, data: *mut c_void) {
    let idx = data as usize;
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            if let Some(path) = state.recent_files.get(idx).cloned() {
                if path.exists() {
                    open_path(state, path);
                } else {
                    state.recent_files.remove(idx);
                    save_recent_files(&state.recent_files);
                    rebuild_recent_submenu(state);
                    show_error_dialog(state.win, "File no longer exists and was removed from Recent.");
                }
            }
        }
    });
}

unsafe extern "C" fn on_clear_recent(_w: *mut GtkWidget, _d: *mut c_void) {
    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            state.recent_files.clear();
            save_recent_files(&state.recent_files);
            rebuild_recent_submenu(state);
        }
    });
}

unsafe extern "C" fn on_drag_data(
    _widget: *mut GtkWidget,
    _drag_ctx: *mut c_void,
    _x: c_int,
    _y: c_int,
    sel_data: *const c_void,
    _info: c_uint,
    _time: c_uint,
    _d: *mut c_void,
) {
    let uris = gtk_selection_data_get_uris(sel_data);
    if uris.is_null() {
        return;
    }
    let mut paths = Vec::new();
    let mut i = 0isize;
    while !(*uris.offset(i)).is_null() {
        let s = CStr::from_ptr(*uris.offset(i)).to_string_lossy();
        if let Some(rest) = s.strip_prefix("file://") {
            let decoded = percent_decode(rest);
            paths.push(PathBuf::from(decoded));
        }
        i += 1;
    }
    g_strfreev(uris);

    APP.with(|a| {
        if let Some(state) = a.borrow_mut().as_mut() {
            let mut opened = 0usize;
            for path in paths {
                if path.is_file() {
                    open_path(state, path);
                    opened += 1;
                } else if path.is_dir() {
                    if let Ok(entries) = fs::read_dir(&path) {
                        for entry in entries.flatten() {
                            if opened >= 12 {
                                break;
                            }
                            let sub = entry.path();
                            if sub.is_file() {
                                if let Ok(bytes) = fs::read(&sub) {
                                    if decode_text_bytes(&bytes).is_ok() {
                                        open_path(state, sub);
                                        opened += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

unsafe extern "C" fn on_key_press(
    _win: *mut GtkWidget,
    event: *const c_void,
    _d: *mut c_void,
) -> c_int {
    let mut keyval: c_uint = 0;
    let mut mods: c_uint = 0;
    gdk_event_get_keyval(event, &mut keyval);
    gdk_event_get_state(event, &mut mods);

    let ctrl = (mods & GDK_CONTROL_MASK) != 0;
    let shift = (mods & GDK_SHIFT_MASK) != 0;
    let alt = (mods & GDK_MOD1_MASK) != 0;

    // Alt+Up / Alt+Down -> opacity; Alt+P -> Always on Top
    if alt {
        if keyval == 0xff52 {
            on_alpha_up(null_mut(), null_mut());
            return GDK_EVENT_STOP;
        }
        if keyval == 0xff54 {
            on_alpha_down(null_mut(), null_mut());
            return GDK_EVENT_STOP;
        }
        if keyval == b'p' as c_uint || keyval == b'P' as c_uint {
            on_toggle_pin(null_mut(), null_mut());
            return GDK_EVENT_STOP;
        }
    }

    if !ctrl {
        return GDK_EVENT_PROPAGATE;
    }

    match keyval {
        k if k == b't' as c_uint || k == b'n' as c_uint => {
            on_new_tab(null_mut(), null_mut());
            GDK_EVENT_STOP
        }
        k if k == b'w' as c_uint => {
            on_close_active_tab(null_mut(), null_mut());
            GDK_EVENT_STOP
        }
        k if k == b'o' as c_uint => {
            on_open(null_mut(), null_mut());
            GDK_EVENT_STOP
        }
        k if k == b'p' as c_uint => {
            on_print(null_mut(), null_mut());
            GDK_EVENT_STOP
        }
        k if k == b's' as c_uint || k == b'S' as c_uint => {
            if shift {
                on_save_as(null_mut(), null_mut());
            } else {
                on_save(null_mut(), null_mut());
            }
            GDK_EVENT_STOP
        }
        k if (k == b'c' as c_uint || k == b'C' as c_uint) && shift => {
            on_copy_all(null_mut(), null_mut());
            GDK_EVENT_STOP
        }
        k if k == b'+' as c_uint || k == b'=' as c_uint => {
            on_zoom_in(null_mut(), null_mut());
            GDK_EVENT_STOP
        }
        k if k == b'-' as c_uint => {
            on_zoom_out(null_mut(), null_mut());
            GDK_EVENT_STOP
        }
        k if k == b'0' as c_uint => {
            on_zoom_reset(null_mut(), null_mut());
            GDK_EVENT_STOP
        }
        0xff09 | 0xfe20 => {
            // Ctrl+Tab / Ctrl+Shift+Tab
            APP.with(|a| {
                if let Some(state) = a.borrow().as_ref() {
                    let n = gtk_notebook_get_n_pages(state.notebook);
                    if n > 1 {
                        let cur = gtk_notebook_get_current_page(state.notebook);
                        let next = if shift { (cur + n - 1) % n } else { (cur + 1) % n };
                        gtk_notebook_set_current_page(state.notebook, next);
                    }
                }
            });
            GDK_EVENT_STOP
        }
        _ => GDK_EVENT_PROPAGATE,
    }
}

unsafe fn build_file_submenu() -> (*mut GtkWidget, *mut GtkWidget) {
    let sub = gtk_menu_new();
    let m_new = gtk_menu_item_new_with_label(cstr("New tab\tCtrl+T").as_ptr());
    let m_open = gtk_menu_item_new_with_label(cstr("Open...\tCtrl+O").as_ptr());
    let m_recent = gtk_menu_item_new_with_label(cstr("Recent").as_ptr());
    let m_save = gtk_menu_item_new_with_label(cstr("Save\tCtrl+S").as_ptr());
    let m_save_as = gtk_menu_item_new_with_label(cstr("Save as...\tCtrl+Shift+S").as_ptr());
    let m_print = gtk_menu_item_new_with_label(cstr("Print...\tCtrl+P").as_ptr());
    let m_close = gtk_menu_item_new_with_label(cstr("Close tab\tCtrl+W").as_ptr());
    let m_exit = gtk_menu_item_new_with_label(cstr("Exit").as_ptr());

    connect(m_new, "activate", on_new_tab as *const c_void, null_mut());
    connect(m_open, "activate", on_open as *const c_void, null_mut());
    connect(m_save, "activate", on_save as *const c_void, null_mut());
    connect(m_save_as, "activate", on_save_as as *const c_void, null_mut());
    connect(m_print, "activate", on_print as *const c_void, null_mut());
    connect(m_close, "activate", on_close_active_tab as *const c_void, null_mut());
    connect(m_exit, "activate", on_exit as *const c_void, null_mut());

    gtk_menu_shell_append(sub, m_new);
    gtk_menu_shell_append(sub, m_open);
    gtk_menu_shell_append(sub, m_recent);
    gtk_menu_shell_append(sub, m_save);
    gtk_menu_shell_append(sub, m_save_as);
    gtk_menu_shell_append(sub, gtk_separator_menu_item_new());
    gtk_menu_shell_append(sub, m_print);
    gtk_menu_shell_append(sub, gtk_separator_menu_item_new());
    gtk_menu_shell_append(sub, m_close);
    gtk_menu_shell_append(sub, m_exit);
    (sub, m_recent)
}

unsafe fn build_view_submenu(state: &AppState) -> *mut GtkWidget {
    let sub = gtk_menu_new();
    let m_zin = gtk_menu_item_new_with_label(cstr("Zoom in\tCtrl++").as_ptr());
    let m_zout = gtk_menu_item_new_with_label(cstr("Zoom out\tCtrl+-").as_ptr());
    let m_zrst = gtk_menu_item_new_with_label(cstr("Restore default zoom").as_ptr());
    let m_aup = gtk_menu_item_new_with_label(cstr("More opaque\tAlt+Up").as_ptr());
    let m_adn = gtk_menu_item_new_with_label(cstr("More transparent\tAlt+Down").as_ptr());
    let m_acc = gtk_menu_item_new_with_label(cstr("Accent").as_ptr());
    let acc_sub = gtk_menu_new();
    for (i, (name, _)) in ACCENTS.iter().enumerate() {
        let item = gtk_check_menu_item_new_with_label(cstr(name).as_ptr());
        gtk_check_menu_item_set_active(item, if i == state.accent_idx { 1 } else { 0 });
        connect(item, "activate", on_set_accent as *const c_void, i as *mut c_void);
        gtk_menu_shell_append(acc_sub, item);
    }
    gtk_menu_item_set_submenu(m_acc, acc_sub);

    let m_wrap = gtk_check_menu_item_new_with_label(cstr("Word wrap").as_ptr());
    gtk_check_menu_item_set_active(m_wrap, if state.word_wrap { 1 } else { 0 });
    let m_pin = gtk_check_menu_item_new_with_label(cstr("Always on top\tAlt+P").as_ptr());
    gtk_check_menu_item_set_active(m_pin, if state.always_on_top { 1 } else { 0 });
    let m_eol = gtk_menu_item_new_with_label(cstr("Toggle line endings (CRLF / LF)").as_ptr());
    let m_desktop = gtk_check_menu_item_new_with_label(cstr("Add to App Launcher (.desktop)").as_ptr());
    gtk_check_menu_item_set_active(m_desktop, if is_desktop_entry_enabled() { 1 } else { 0 });

    connect(m_zin, "activate", on_zoom_in as *const c_void, null_mut());
    connect(m_zout, "activate", on_zoom_out as *const c_void, null_mut());
    connect(m_zrst, "activate", on_zoom_reset as *const c_void, null_mut());
    connect(m_aup, "activate", on_alpha_up as *const c_void, null_mut());
    connect(m_adn, "activate", on_alpha_down as *const c_void, null_mut());
    connect(m_wrap, "toggled", on_toggle_wrap as *const c_void, null_mut());
    connect(m_pin, "toggled", on_toggle_pin as *const c_void, null_mut());
    connect(m_eol, "activate", on_toggle_eol as *const c_void, null_mut());
    connect(m_desktop, "toggled", on_toggle_launcher as *const c_void, null_mut());

    gtk_menu_shell_append(sub, m_zin);
    gtk_menu_shell_append(sub, m_zout);
    gtk_menu_shell_append(sub, m_zrst);
    gtk_menu_shell_append(sub, gtk_separator_menu_item_new());
    gtk_menu_shell_append(sub, m_aup);
    gtk_menu_shell_append(sub, m_adn);
    gtk_menu_shell_append(sub, gtk_separator_menu_item_new());
    gtk_menu_shell_append(sub, m_acc);
    gtk_menu_shell_append(sub, gtk_separator_menu_item_new());
    gtk_menu_shell_append(sub, m_wrap);
    gtk_menu_shell_append(sub, m_pin);
    gtk_menu_shell_append(sub, m_eol);
    gtk_menu_shell_append(sub, m_desktop);
    sub
}

pub fn run() {
    unsafe {
        let mut argc = 0;
        let mut argv: *mut *mut c_char = null_mut();
        gtk_init(&mut argc, &mut argv);

        let win = gtk_window_new(GTK_WINDOW_TOPLEVEL);
        gtk_window_set_title(win, cstr("Slate").as_ptr());
        gtk_window_set_default_size(win, 900, 580);

        let vbox = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
        gtk_container_add(win, vbox);

        // Top menu bar + right-aligned Copy all button
        let menu_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
        let menubar = gtk_menu_bar_new();
        let file_item = gtk_menu_item_new_with_label(cstr("File").as_ptr());
        let edit_item = gtk_menu_item_new_with_label(cstr("Edit").as_ptr());
        let view_item = gtk_menu_item_new_with_label(cstr("View").as_ptr());

        let edit_sub = gtk_menu_new();
        let m_cut = gtk_menu_item_new_with_label(cstr("Cut\tCtrl+X").as_ptr());
        let m_copy = gtk_menu_item_new_with_label(cstr("Copy\tCtrl+C").as_ptr());
        let m_paste = gtk_menu_item_new_with_label(cstr("Paste\tCtrl+V").as_ptr());
        let m_sel = gtk_menu_item_new_with_label(cstr("Select all\tCtrl+A").as_ptr());
        let m_call = gtk_menu_item_new_with_label(cstr("Copy all\tCtrl+Shift+C").as_ptr());
        connect(m_cut, "activate", on_cut as *const c_void, null_mut());
        connect(m_copy, "activate", on_copy as *const c_void, null_mut());
        connect(m_paste, "activate", on_paste as *const c_void, null_mut());
        connect(m_sel, "activate", on_select_all as *const c_void, null_mut());
        connect(m_call, "activate", on_copy_all as *const c_void, null_mut());
        gtk_menu_shell_append(edit_sub, m_cut);
        gtk_menu_shell_append(edit_sub, m_copy);
        gtk_menu_shell_append(edit_sub, m_paste);
        gtk_menu_shell_append(edit_sub, gtk_separator_menu_item_new());
        gtk_menu_shell_append(edit_sub, m_sel);
        gtk_menu_shell_append(edit_sub, m_call);
        gtk_menu_item_set_submenu(edit_item, edit_sub);

        gtk_menu_shell_append(menubar, file_item);
        gtk_menu_shell_append(menubar, edit_item);
        gtk_menu_shell_append(menubar, view_item);

        let copy_all_btn = gtk_button_new_with_label(cstr("Copy all").as_ptr());
        connect(copy_all_btn, "clicked", on_copy_all as *const c_void, null_mut());

        gtk_box_pack_start(menu_row, menubar, 1, 1, 0);
        gtk_box_pack_end(menu_row, copy_all_btn, 0, 0, 6);
        gtk_box_pack_start(vbox, menu_row, 0, 0, 0);

        // Notebook with '+' button
        let notebook = gtk_notebook_new();
        gtk_notebook_set_scrollable(notebook, 1);
        gtk_notebook_set_show_border(notebook, 0);
        let plus_btn = gtk_button_new_with_label(cstr("+").as_ptr());
        connect(plus_btn, "clicked", on_new_tab as *const c_void, null_mut());
        gtk_widget_show_all(plus_btn);
        gtk_notebook_set_action_widget(notebook, plus_btn, GTK_PACK_END);
        gtk_box_pack_start(vbox, notebook, 1, 1, 0);

        // Status bar
        let status_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 12);
        let status_left = gtk_label_new(cstr("Ln 1, Col 1     0 characters     Plain text").as_ptr());
        gtk_label_set_xalign(status_left, 0.0);
        let status_right_ev = gtk_event_box_new();
        let status_right = gtk_label_new(cstr("100%     Unix (LF)     UTF-8").as_ptr());
        gtk_container_add(status_right_ev, status_right);
        connect(status_right_ev, "button-press-event", on_status_click as *const c_void, null_mut());
        gtk_box_pack_start(status_row, status_left, 1, 1, 12);
        gtk_box_pack_end(status_row, status_right_ev, 0, 0, 12);
        gtk_box_pack_start(vbox, status_row, 0, 0, 4);

        let css_provider = gtk_css_provider_new();
        gtk_style_context_add_provider_for_screen(
            gtk_widget_get_screen(win),
            css_provider,
            800, // GTK_STYLE_PROVIDER_PRIORITY_USER
        );

        let (file_sub, recent_menu_item) = build_file_submenu();
        let accent_idx = load_accent_idx();
        let mut state = AppState {
            win,
            notebook,
            css_provider,
            copy_all_btn,
            status_left,
            status_right,
            recent_menu_item,
            tabs: Vec::new(),
            next_untitled: 1,
            font_pt: 11,
            opacity: 1.0,
            word_wrap: true,
            always_on_top: false,
            accent_idx,
            recent_files: load_recent_files(),
            context_tab_page: null_mut(),
        };

        apply_css(&state);
        gtk_menu_item_set_submenu(file_item, file_sub);
        rebuild_recent_submenu(&state);
        gtk_menu_item_set_submenu(view_item, build_view_submenu(&state));

        let target_str = cstr("text/uri-list");
        let target = GtkTargetEntry {
            target: target_str.as_ptr(),
            flags: 0,
            info: 0,
        };
        gtk_drag_dest_set(win, GTK_DEST_DEFAULT_ALL, &target, 1, GDK_ACTION_COPY);
        connect(win, "drag-data-received", on_drag_data as *const c_void, null_mut());
        connect(win, "delete-event", on_delete_event as *const c_void, null_mut());
        connect(win, "key-press-event", on_key_press as *const c_void, null_mut());
        connect(notebook, "switch-page", on_switch_page as *const c_void, null_mut());
        connect(notebook, "page-reordered", on_page_reordered as *const c_void, null_mut());

        let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
        if args.is_empty() {
            add_tab(&mut state, None, None, false);
        } else {
            for p in args {
                open_path(&mut state, p);
            }
            if state.tabs.is_empty() {
                add_tab(&mut state, None, None, false);
            }
        }

        APP.with(|a| *a.borrow_mut() = Some(state));
        gtk_widget_show_all(win);
        gtk_main();
    }
}
