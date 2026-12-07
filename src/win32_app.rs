use std::cell::Cell;
use std::fs;
use std::mem::{size_of, zeroed};
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    GlobalFree, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Dwm::{DwmExtendFrameIntoClientArea, DwmSetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW,
    CreatePen, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect,
    GetDeviceCaps, GetStockObject, InvalidateRect, LineTo, MoveToEx, Rectangle, RoundRect,
    SelectObject, SetBkColor, SetBkMode, SetTextColor, SetViewportOrgEx, DT_CALCRECT, DT_CENTER,
    DT_END_ELLIPSIS, DT_EXPANDTABS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK,
    HBRUSH, HDC, HFONT, HORZRES, HPEN, LOGPIXELSX, LOGPIXELSY, NULL_BRUSH, PAINTSTRUCT, PS_SOLID,
    SRCCOPY, TRANSPARENT, VERTRES,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegDeleteTreeW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, REG_SZ,
};
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, PrintDlgW, OFN_EXPLORER, OFN_FILEMUSTEXIST,
    OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW, PD_NOPAGENUMS, PD_NOSELECTION,
    PD_RETURNDC, PD_USEDEVMODECOPIESANDCOLLATE, PRINTDLGW,
};
use windows_sys::Win32::UI::Controls::{
    EM_GETMODIFY, EM_GETSEL, EM_SETLIMITTEXT, EM_SETMODIFY, EM_SETSEL, MARGINS,
};
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForSystem, GetDpiForWindow, GetSystemMetricsForDpi, SetProcessDpiAwarenessContext,
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, SetFocus, TrackMouseEvent, TME_LEAVE,
    TRACKMOUSEEVENT, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows_sys::Win32::UI::Shell::{
    DragAcceptFiles, DragFinish, DragQueryFileW, ShellExecuteW, HDROP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CallWindowProcW, CreateIconFromResourceEx, CreatePopupMenu, CreateWindowExW,
    DefWindowProcW, DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW, DrawIconEx,
    GetClientRect, GetCursorPos, GetMessageW, GetParent, GetWindowLongPtrW, GetWindowLongW,
    GetWindowPlacement, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, KillTimer,
    LoadCursorW, MessageBoxW, MoveWindow, PostQuitMessage, RegisterClassW, SendMessageW, SetCursor,
    SetForegroundWindow, SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW, SetWindowLongW,
    SetWindowPos, SetWindowTextW, ShowWindow, TrackPopupMenu, TranslateMessage, CS_HREDRAW,
    CS_VREDRAW, CW_USEDEFAULT, DI_NORMAL, EN_CHANGE, ES_AUTOVSCROLL, ES_MULTILINE, ES_NOHIDESEL,
    ES_WANTRETURN, GWLP_USERDATA, GWLP_WNDPROC, GWL_EXSTYLE, HICON, HMENU, HTBOTTOM, HTBOTTOMLEFT,
    HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, ICON_BIG,
    ICON_SMALL, IDC_ARROW, IDC_SIZEWE, IDCANCEL, IDYES, LWA_ALPHA, MB_ICONQUESTION, MB_YESNO,
    MB_YESNOCANCEL, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, MSG, NCCALCSIZE_PARAMS,
    SM_CXFRAME, SM_CXPADDEDBORDER, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER,
    SWP_NOSIZE, SW_HIDE, SW_MAXIMIZE, SW_RESTORE, SW_SHOW, SW_SHOWMINIMIZED, TPM_LEFTALIGN,
    TPM_TOPALIGN, WINDOWPLACEMENT, WM_CAPTURECHANGED, WM_CLOSE, WM_COMMAND, WM_CREATE,
    WM_CTLCOLOREDIT, WM_DESTROY, WM_DPICHANGED, WM_DROPFILES, WM_ERASEBKGND, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MOUSEMOVE, WM_NCCALCSIZE, WM_NCHITTEST,
    WM_PAINT, WM_RBUTTONUP, WM_SETFONT, WM_SETICON, WM_SETREDRAW, WM_SIZE, WM_TIMER, WNDCLASSW,
    WNDPROC, WS_CHILD, WS_CLIPCHILDREN, WS_EX_LAYERED, WS_OVERLAPPEDWINDOW, WS_VISIBLE, WS_VSCROLL,
};

use crate::formats::{
    decode_text_bytes, detect_crlf, file_dialog_filter_utf16, format_display_name,
    normalize_to_crlf, normalize_to_lf, to_wide,
};

static ICON_BYTES: &[u8] = include_bytes!("../assets/slate.ico");

#[link(name = "uxtheme")]
extern "system" {
    fn SetWindowTheme(
        hwnd: HWND,
        psz_sub_app_name: *const u16,
        psz_sub_id_list: *const u16,
    ) -> i32;
}

#[repr(C)]
#[allow(non_snake_case)]
struct DOCINFOW {
    cbSize: i32,
    lpszDocName: *const u16,
    lpszOutput: *const u16,
    lpszDatatype: *const u16,
    fwType: u32,
}

#[link(name = "gdi32")]
extern "system" {
    fn StartDocW(hdc: HDC, lpdi: *const DOCINFOW) -> i32;
    fn EndDoc(hdc: HDC) -> i32;
    fn StartPage(hdc: HDC) -> i32;
    fn EndPage(hdc: HDC) -> i32;
}

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

const COL_BAR: u32 = rgb(20, 22, 27);
const COL_EDITOR: u32 = rgb(28, 30, 36);
const COL_HOVER: u32 = rgb(40, 43, 52);
const COL_CLOSE_HOVER: u32 = rgb(196, 43, 28);
const COL_BORDER: u32 = rgb(46, 50, 61);
const COL_TEXT: u32 = rgb(236, 238, 242);
const COL_MUTED: u32 = rgb(147, 153, 168);

const ACCENTS: &[(&str, u32)] = &[
    ("Mint", rgb(52, 211, 153)),
    ("Amber", rgb(245, 158, 11)),
    ("Ice Blue", rgb(56, 189, 248)),
    ("Violet", rgb(167, 139, 250)),
    ("Rose", rgb(251, 113, 133)),
    ("Monochrome", rgb(236, 238, 242)),
];

const TAB_BAR_H: i32 = 34;
const MENU_BAR_H: i32 = 28;
const STATUS_BAR_H: i32 = 24;
const TOP_TOTAL_H: i32 = TAB_BAR_H + MENU_BAR_H;
const CAPTION_BTN_W: i32 = 46;
const PAD_X: i32 = 14;
const PAD_Y: i32 = 8;

const ID_EDIT_BASE: usize = 2000;
const WM_MOUSELEAVE: u32 = 0x02A3;
const EM_LINEINDEX: u32 = 0x00BB;
const EM_LINEFROMCHAR: u32 = 0x00C9;
const EM_SETMARGINS: u32 = 0x00D3;
const EC_LEFTMARGIN: WPARAM = 0x0001;
const EC_RIGHTMARGIN: WPARAM = 0x0002;

// Menu command IDs
const CMD_NEW_TAB: usize = 3001;
const CMD_OPEN: usize = 3002;
const CMD_SAVE: usize = 3003;
const CMD_SAVE_AS: usize = 3004;
const CMD_CLOSE_TAB: usize = 3005;
const CMD_EXIT: usize = 3006;
const CMD_PRINT: usize = 3007;

const CMD_UNDO: usize = 3101;
const CMD_CUT: usize = 3102;
const CMD_COPY: usize = 3103;
const CMD_PASTE: usize = 3104;
const CMD_SELECT_ALL: usize = 3105;
const CMD_COPY_ALL: usize = 3106;

const TIMER_COPY_FEEDBACK: usize = 1;

const CMD_ZOOM_IN: usize = 3201;
const CMD_ZOOM_OUT: usize = 3202;
const CMD_ZOOM_RESET: usize = 3203;
const CMD_ALPHA_UP: usize = 3204;
const CMD_ALPHA_DOWN: usize = 3205;
const CMD_WORD_WRAP: usize = 3206;
const CMD_CONTEXT_MENU: usize = 3207;
const CMD_ALWAYS_ON_TOP: usize = 3208;
const CMD_LINE_ENDINGS: usize = 3209;

const CMD_CLEAR_RECENT: usize = 3300;
const CMD_RECENT_BASE: usize = 3301;
const MAX_RECENT: usize = 10;

const CMD_TAB_CLOSE: usize = 3401;
const CMD_TAB_CLOSE_OTHERS: usize = 3402;
const CMD_TAB_CLOSE_RIGHT: usize = 3403;
const CMD_TAB_COPY_PATH: usize = 3404;
const CMD_TAB_OPEN_FOLDER: usize = 3405;

const CMD_ACCENT_BASE: usize = 3500;

const MF_POPUP: u32 = 0x0000_0010;
const MF_GRAYED: u32 = 0x0000_0001;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HitZone {
    None,
    Tab(usize),
    TabClose(usize),
    NewTab,
    CapMin,
    CapMax,
    CapClose,
    MenuFile,
    MenuEdit,
    MenuView,
    CopyAll,
    StatusLineEnding,
}

struct Tab {
    edit: HWND,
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

struct AppState {
    hinstance: HINSTANCE,
    hwnd_main: HWND,
    dpi: i32,
    app_icon: HICON,
    ui_font: HFONT,
    edit_font: HFONT,
    brush_bar: HBRUSH,
    brush_editor: HBRUSH,
    brush_hover: HBRUSH,
    brush_close_hover: HBRUSH,
    brush_accent: HBRUSH,
    pen_border: HPEN,
    pen_hover: HPEN,
    pen_editor: HPEN,
    accent_idx: usize,
    edit_font_size: i32,
    alpha: u8,
    word_wrap: bool,
    always_on_top: bool,
    tabs: Vec<Tab>,
    active: usize,
    next_untitled: usize,
    next_edit_id: usize,
    hover: HitZone,
    tracking_mouse: bool,
    tab_rects: Vec<(RECT, RECT)>,
    new_tab_rect: RECT,
    copied_feedback: bool,
    recent_files: Vec<PathBuf>,
    dragging_tab: Option<usize>,
    drag_start_x: i32,
    drag_moved: bool,
    context_tab_idx: usize,
}

impl AppState {
    fn accent_col(&self) -> u32 {
        ACCENTS.get(self.accent_idx).map(|a| a.1).unwrap_or(ACCENTS[0].1)
    }
    fn s(&self, px: i32) -> i32 {
        (px * self.dpi + 48) / 96
    }
    fn tab_h(&self) -> i32 {
        self.s(TAB_BAR_H)
    }
    fn top_h(&self) -> i32 {
        self.s(TOP_TOTAL_H)
    }
    fn status_h(&self) -> i32 {
        self.s(STATUS_BAR_H)
    }
    fn cap_w(&self) -> i32 {
        self.s(CAPTION_BTN_W)
    }
}

thread_local! {
    static APP_PTR: Cell<*mut AppState> = const { Cell::new(null_mut()) };
}

unsafe fn with_app<R>(f: impl FnOnce(&mut AppState) -> R) -> Option<R> {
    let ptr = APP_PTR.with(|c| c.get());
    if ptr.is_null() {
        None
    } else {
        Some(f(&mut *ptr))
    }
}

unsafe fn make_font(name: &str, height: i32, weight: i32) -> HFONT {
    let wide = to_wide(name);
    CreateFontW(
        -height,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        1,
        0,
        0,
        5, // CLEARTYPE_QUALITY
        0,
        wide.as_ptr(),
    )
}

unsafe fn load_embedded_icon() -> HICON {
    if ICON_BYTES.len() > 22 {
        let png_slice = &ICON_BYTES[22..];
        CreateIconFromResourceEx(
            png_slice.as_ptr(),
            png_slice.len() as u32,
            1,
            0x00030000,
            0,
            0,
            0,
        )
    } else {
        null_mut()
    }
}

unsafe fn enable_dark_uxtheme() {
    let lib = LoadLibraryW(to_wide("uxtheme.dll").as_ptr());
    if !lib.is_null() {
        // Ordinal 135 = SetPreferredAppMode(AllowDark = 2)
        if let Some(proc) = GetProcAddress(lib, 135usize as *const u8) {
            let f: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(proc);
            f(2);
        }
    }
}

unsafe fn is_maximized(hwnd: HWND) -> bool {
    let mut wp: WINDOWPLACEMENT = zeroed();
    wp.length = size_of::<WINDOWPLACEMENT>() as u32;
    GetWindowPlacement(hwnd, &mut wp);
    wp.showCmd == SW_MAXIMIZE as u32
}

unsafe extern "system" fn edit_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_DROPFILES {
        let parent = GetParent(hwnd);
        if !parent.is_null() {
            return SendMessageW(parent, WM_DROPFILES, wparam, lparam);
        }
    }
    let orig_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
    if orig_ptr != 0 {
        let orig: WNDPROC = std::mem::transmute(orig_ptr);
        CallWindowProcW(orig, hwnd, msg, wparam, lparam)
    } else {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

unsafe fn create_edit(state: &mut AppState) -> HWND {
    let class = to_wide("EDIT");
    let empty = to_wide("");
    let mut style = WS_CHILD
        | WS_VSCROLL
        | ES_MULTILINE as u32
        | ES_AUTOVSCROLL as u32
        | ES_NOHIDESEL as u32
        | ES_WANTRETURN as u32;
    if !state.word_wrap {
        style |= 0x00100000; // WS_HSCROLL
    }
    let id = state.next_edit_id;
    state.next_edit_id += 1;
    let hwnd = CreateWindowExW(
        0,
        class.as_ptr(),
        empty.as_ptr(),
        style,
        0,
        state.top_h() + state.s(PAD_Y),
        400,
        400,
        state.hwnd_main,
        id as HMENU,
        state.hinstance,
        null(),
    );
    let _ = SetWindowTheme(hwnd, to_wide("DarkMode_Explorer").as_ptr(), null());
    DragAcceptFiles(hwnd, 1);
    let orig = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, edit_subclass_proc as *const () as isize);
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, orig);
    SendMessageW(hwnd, EM_SETLIMITTEXT, 0, 0);
    SendMessageW(hwnd, WM_SETFONT, state.edit_font as WPARAM, 1);
    let margin = state.s(PAD_X) as isize;
    SendMessageW(
        hwnd,
        EM_SETMARGINS,
        EC_LEFTMARGIN | EC_RIGHTMARGIN,
        ((margin << 16) | margin) as LPARAM,
    );
    SendMessageW(hwnd, EM_SETMODIFY, 0, 0);
    hwnd
}

unsafe fn layout_children(state: &mut AppState) {
    let mut rc: RECT = zeroed();
    GetClientRect(state.hwnd_main, &mut rc);
    let w = (rc.right - rc.left).max(state.s(200));
    let h = (rc.bottom - rc.top).max(state.s(160));

    let py = state.s(PAD_Y);
    let top_h = state.top_h();
    let status_h = state.status_h();
    let edit_h = (h - top_h - status_h - py).max(40);
    let margin = state.s(PAD_X) as isize;
    for tab in &state.tabs {
        MoveWindow(tab.edit, 0, top_h + py, w, edit_h, 1);
        SendMessageW(
            tab.edit,
            EM_SETMARGINS,
            EC_LEFTMARGIN | EC_RIGHTMARGIN,
            ((margin << 16) | margin) as LPARAM,
        );
    }

    recompute_tab_rects(state, w);
}

unsafe fn recompute_tab_rects(state: &mut AppState, win_w: i32) {
    state.tab_rects.clear();
    let tab_h = state.tab_h();
    let cap_w = state.cap_w();
    let max_tabs_right = (win_w - cap_w * 3 - state.s(38)).max(state.s(120));
    let count = state.tabs.len().max(1) as i32;
    let gap = state.s(3);
    let available = (max_tabs_right - state.s(10) - gap * (count - 1)).max(state.s(60));
    let tab_w = (available / count).clamp(state.s(36), state.s(210));

    let mut x = state.s(8);
    for _ in 0..state.tabs.len() {
        let tab_rc = RECT {
            left: x,
            top: state.s(4),
            right: x + tab_w,
            bottom: tab_h,
        };
        let close_rc = RECT {
            left: tab_rc.right - state.s(22).min(tab_w / 2),
            top: state.s(9),
            right: tab_rc.right - state.s(5),
            bottom: tab_h - state.s(5),
        };
        state.tab_rects.push((tab_rc, close_rc));
        x += tab_w + gap;
    }

    state.new_tab_rect = RECT {
        left: x + state.s(2),
        top: state.s(6),
        right: x + state.s(30),
        bottom: tab_h - state.s(4),
    };
}

unsafe fn switch_tab(state: &mut AppState, new_idx: usize) {
    if new_idx >= state.tabs.len() {
        return;
    }
    for (i, tab) in state.tabs.iter().enumerate() {
        ShowWindow(tab.edit, if i == new_idx { SW_SHOW } else { SW_HIDE });
    }
    state.active = new_idx;
    SetFocus(state.tabs[new_idx].edit);
    InvalidateRect(state.hwnd_main, null(), 0);
}

unsafe fn add_tab(state: &mut AppState, path: Option<PathBuf>, content: Option<&str>) {
    let edit = create_edit(state);
    if let Some(text) = content {
        let wide = to_wide(text);
        SetWindowTextW(edit, wide.as_ptr());
        SendMessageW(edit, EM_SETMODIFY, 0, 0);
    }

    let untitled_num = if path.is_none() {
        let n = state.next_untitled;
        state.next_untitled += 1;
        n
    } else {
        0
    };

    state.tabs.push(Tab {
        edit,
        path,
        untitled_num,
        dirty: false,
        use_crlf: true,
    });
    let idx = state.tabs.len() - 1;
    layout_children(state);
    switch_tab(state, idx);
}

unsafe fn read_edit_text(edit: HWND) -> String {
    let len = GetWindowTextLengthW(edit);
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let copied = GetWindowTextW(edit, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..copied as usize])
}

fn portable_file_path(filename: &str) -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(filename)))
}

fn appdata_file_path(filename: &str) -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("Slate").join(filename))
}

fn read_config_text(portable_name: &str, appdata_name: &str) -> Option<String> {
    portable_file_path(portable_name)
        .and_then(|p| fs::read_to_string(p).ok())
        .or_else(|| appdata_file_path(appdata_name).and_then(|p| fs::read_to_string(p).ok()))
}

fn write_config_text(portable_name: &str, appdata_name: &str, body: &str) {
    if let Some(p) = portable_file_path(portable_name) {
        if fs::write(&p, body).is_ok() {
            return;
        }
    }
    if let Some(p) = appdata_file_path(appdata_name) {
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(p, body);
    }
}

fn load_accent_idx() -> usize {
    read_config_text("slate_settings.txt", "settings.txt")
        .and_then(|s| s.trim().parse::<usize>().ok())
        .filter(|&idx| idx < ACCENTS.len())
        .unwrap_or(0)
}

fn save_accent_idx(idx: usize) {
    write_config_text("slate_settings.txt", "settings.txt", &idx.to_string());
}

unsafe fn set_accent(state: &mut AppState, idx: usize) {
    if idx >= ACCENTS.len() {
        return;
    }
    state.accent_idx = idx;
    let old = state.brush_accent;
    state.brush_accent = CreateSolidBrush(ACCENTS[idx].1);
    if !old.is_null() {
        DeleteObject(old as _);
    }
    save_accent_idx(idx);
    let mut rc: RECT = zeroed();
    GetClientRect(state.hwnd_main, &mut rc);
    let top_rc = RECT {
        left: 0,
        top: 0,
        right: rc.right,
        bottom: state.top_h(),
    };
    InvalidateRect(state.hwnd_main, &top_rc, 0);
}

unsafe fn copy_str_to_clipboard(hwnd: HWND, text: &str) {
    let wide = to_wide(text);
    let bytes = wide.len() * 2;
    let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
    if hmem.is_null() {
        return;
    }
    let dst = GlobalLock(hmem) as *mut u16;
    if dst.is_null() {
        GlobalFree(hmem);
        return;
    }
    std::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
    GlobalUnlock(hmem);
    if OpenClipboard(hwnd) != 0 {
        EmptyClipboard();
        if SetClipboardData(13 /* CF_UNICODETEXT */, hmem).is_null() {
            GlobalFree(hmem);
        }
        CloseClipboard();
    } else {
        GlobalFree(hmem);
    }
}

unsafe fn open_containing_folder(hwnd: HWND, path: &std::path::Path) {
    let args = to_wide(&format!("/select,\"{}\"", path.display()));
    let op = to_wide("open");
    let exe = to_wide("explorer.exe");
    ShellExecuteW(hwnd, op.as_ptr(), exe.as_ptr(), args.as_ptr(), null(), SW_SHOW);
}

unsafe fn show_tab_context_menu(state: &mut AppState, idx: usize) {
    if idx >= state.tabs.len() {
        return;
    }
    state.context_tab_idx = idx;
    let menu = CreatePopupMenu();
    AppendMenuW(menu, MF_STRING, CMD_TAB_CLOSE, to_wide("Close\tCtrl+W").as_ptr());

    let others_flag = MF_STRING | if state.tabs.len() <= 1 { MF_GRAYED } else { 0 };
    AppendMenuW(menu, others_flag, CMD_TAB_CLOSE_OTHERS, to_wide("Close others").as_ptr());

    let right_flag = MF_STRING | if idx + 1 >= state.tabs.len() { MF_GRAYED } else { 0 };
    AppendMenuW(
        menu,
        right_flag,
        CMD_TAB_CLOSE_RIGHT,
        to_wide("Close tabs to the right").as_ptr(),
    );

    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    let path_flag = MF_STRING | if state.tabs[idx].path.is_none() { MF_GRAYED } else { 0 };
    AppendMenuW(menu, path_flag, CMD_TAB_COPY_PATH, to_wide("Copy file path").as_ptr());
    AppendMenuW(
        menu,
        path_flag,
        CMD_TAB_OPEN_FOLDER,
        to_wide("Open containing folder").as_ptr(),
    );

    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_TOPALIGN, pt.x, pt.y, 0, state.hwnd_main, null());
    DestroyMenu(menu);
}

fn load_recent_files() -> Vec<PathBuf> {
    let Some(text) = read_config_text("slate_recent.txt", "recent.txt") else {
        return Vec::new();
    };
    text.lines()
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
    write_config_text("slate_recent.txt", "recent.txt", &body);
}

fn record_recent(state: &mut AppState, path: &std::path::Path) {
    let p = path.to_path_buf();
    state.recent_files.retain(|x| x != &p);
    state.recent_files.insert(0, p);
    state.recent_files.truncate(MAX_RECENT);
    save_recent_files(&state.recent_files);
}

unsafe fn reg_set_sz(hkey: HKEY, name: Option<&str>, value: &str) -> bool {
    let wide_val = to_wide(value);
    let wide_name = name.map(to_wide);
    let name_ptr = wide_name.as_ref().map(|v| v.as_ptr()).unwrap_or(null());
    RegSetValueExW(
        hkey,
        name_ptr,
        0,
        REG_SZ,
        wide_val.as_ptr() as *const u8,
        (wide_val.len() * 2) as u32,
    ) == 0
}

unsafe fn is_context_menu_enabled() -> bool {
    let mut hkey: HKEY = null_mut();
    let subkey = to_wide(r"Software\Classes\*\shell\Slate\command");
    let ok = RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) == 0;
    if ok {
        RegCloseKey(hkey);
    }
    ok
}

unsafe fn toggle_context_menu(hwnd: HWND) {
    let base_subkey = to_wide(r"Software\Classes\*\shell\Slate");
    if is_context_menu_enabled() {
        let res = RegDeleteTreeW(HKEY_CURRENT_USER, base_subkey.as_ptr());
        if res != 0 {
            let msg = to_wide("Could not remove 'Open with Slate' context menu entry.");
            let title = to_wide("Slate");
            MessageBoxW(hwnd, msg.as_ptr(), title.as_ptr(), 0x10);
        }
        return;
    }

    let Ok(exe_path) = std::env::current_exe() else {
        return;
    };
    let exe_str = exe_path.to_string_lossy();
    let mut hkey: HKEY = null_mut();
    if RegCreateKeyW(HKEY_CURRENT_USER, base_subkey.as_ptr(), &mut hkey) == 0 {
        reg_set_sz(hkey, None, "Open with Slate");
        reg_set_sz(hkey, Some("Icon"), &format!("\"{exe_str}\",0"));
        RegCloseKey(hkey);
    }

    let cmd_subkey = to_wide(r"Software\Classes\*\shell\Slate\command");
    let mut hcmd: HKEY = null_mut();
    if RegCreateKeyW(HKEY_CURRENT_USER, cmd_subkey.as_ptr(), &mut hcmd) == 0 {
        reg_set_sz(hcmd, None, &format!("\"{exe_str}\" \"%1\""));
        RegCloseKey(hcmd);
    }
}

unsafe fn save_tab(state: &mut AppState, idx: usize, save_as: bool) -> bool {
    let Some(tab) = state.tabs.get(idx) else {
        return false;
    };

    let target_path = if !save_as && tab.path.is_some() {
        tab.path.clone()
    } else {
        let mut file_buf = [0u16; 1024];
        let clean_name = tab.title().trim_start_matches("• ").to_string();
        let default_name = to_wide(&clean_name);
        let copy_len = default_name.len().min(file_buf.len() - 1);
        file_buf[..copy_len].copy_from_slice(&default_name[..copy_len]);

        let filter = file_dialog_filter_utf16();
        let def_ext = to_wide("txt");

        let mut ofn: OPENFILENAMEW = zeroed();
        ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = state.hwnd_main;
        ofn.lpstrFilter = filter.as_ptr();
        ofn.nFilterIndex = 1;
        ofn.lpstrFile = file_buf.as_mut_ptr();
        ofn.nMaxFile = file_buf.len() as u32;
        ofn.lpstrDefExt = def_ext.as_ptr();
        ofn.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST;

        if GetSaveFileNameW(&mut ofn) == 0 {
            return false;
        }
        let end = file_buf.iter().position(|&c| c == 0).unwrap_or(0);
        Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..end])))
    };

    let Some(path) = target_path else {
        return false;
    };

    let raw_text = read_edit_text(state.tabs[idx].edit);
    let text = if state.tabs[idx].use_crlf {
        normalize_to_crlf(&raw_text)
    } else {
        normalize_to_lf(&raw_text)
    };
    match fs::write(&path, text.as_bytes()) {
        Ok(()) => {
            record_recent(state, &path);
            let tab = &mut state.tabs[idx];
            tab.path = Some(path);
            tab.dirty = false;
            SendMessageW(tab.edit, EM_SETMODIFY, 0, 0);
            InvalidateRect(state.hwnd_main, null(), 0);
            true
        }
        Err(err) => {
            let msg = to_wide(&format!("Could not save file:\n{err}"));
            let title = to_wide("Slate");
            MessageBoxW(state.hwnd_main, msg.as_ptr(), title.as_ptr(), 0x10);
            false
        }
    }
}

unsafe fn open_file_dialog(state: &mut AppState) {
    let mut file_buf = [0u16; 1024];
    let filter = file_dialog_filter_utf16();
    let mut ofn: OPENFILENAMEW = zeroed();
    ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = state.hwnd_main;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.Flags = OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST;

    if GetOpenFileNameW(&mut ofn) == 0 {
        return;
    }
    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(0);
    let path = PathBuf::from(String::from_utf16_lossy(&file_buf[..end]));
    open_path(state, path);
}

unsafe fn open_path(state: &mut AppState, path: PathBuf) {
    if let Some(idx) = state.tabs.iter().position(|t| t.path.as_ref() == Some(&path)) {
        switch_tab(state, idx);
        return;
    }

    match fs::read(&path) {
        Ok(bytes) => match decode_text_bytes(&bytes) {
            Ok(raw_content) => {
                record_recent(state, &path);
                let use_crlf = detect_crlf(&raw_content, true);
                let content = normalize_to_crlf(&raw_content);
                let reuse_empty = state.tabs.len() == 1
                    && state.tabs[0].path.is_none()
                    && !state.tabs[0].dirty
                    && GetWindowTextLengthW(state.tabs[0].edit) == 0;

                if reuse_empty {
                    let wide = to_wide(&content);
                    SetWindowTextW(state.tabs[0].edit, wide.as_ptr());
                    SendMessageW(state.tabs[0].edit, EM_SETMODIFY, 0, 0);
                    state.tabs[0].path = Some(path);
                    state.tabs[0].dirty = false;
                    state.tabs[0].use_crlf = use_crlf;
                    InvalidateRect(state.hwnd_main, null(), 0);
                } else {
                    add_tab(state, Some(path), Some(&content));
                    if let Some(last) = state.tabs.last_mut() {
                        last.use_crlf = use_crlf;
                    }
                }
            }
            Err(reason) => {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("File");
                let msg = to_wide(&format!("Could not open {name}:\n{reason}"));
                let title = to_wide("Slate");
                MessageBoxW(state.hwnd_main, msg.as_ptr(), title.as_ptr(), 0x30);
            }
        },
        Err(err) => {
            let msg = to_wide(&format!("Could not open file:\n{err}"));
            let title = to_wide("Slate");
            MessageBoxW(state.hwnd_main, msg.as_ptr(), title.as_ptr(), 0x10);
        }
    }
}

unsafe fn print_active_tab(state: &AppState) {
    let Some(tab) = state.tabs.get(state.active) else {
        return;
    };
    let text = read_edit_text(tab.edit);
    let doc_name = to_wide(&tab.title().trim_start_matches("• ").to_string());

    let mut pd: PRINTDLGW = zeroed();
    pd.lStructSize = size_of::<PRINTDLGW>() as u32;
    pd.hwndOwner = state.hwnd_main;
    pd.Flags = PD_RETURNDC | PD_NOPAGENUMS | PD_NOSELECTION | PD_USEDEVMODECOPIESANDCOLLATE;
    pd.nCopies = 1;

    if PrintDlgW(&mut pd) == 0 {
        if !pd.hDevMode.is_null() {
            GlobalFree(pd.hDevMode);
        }
        if !pd.hDevNames.is_null() {
            GlobalFree(pd.hDevNames);
        }
        return;
    }

    let hdc = pd.hDC;
    if !hdc.is_null() {
        let dpi_x = GetDeviceCaps(hdc, LOGPIXELSX as i32).max(72);
        let dpi_y = GetDeviceCaps(hdc, LOGPIXELSY as i32).max(72);
        let page_w = GetDeviceCaps(hdc, HORZRES as i32).max(100);
        let page_h = GetDeviceCaps(hdc, VERTRES as i32).max(100);
        let mx = (dpi_x * 3) / 4;
        let my = (dpi_y * 3) / 4;
        let print_w = (page_w - mx * 2).max(100);
        let print_bottom = (page_h - my).max(my + 100);

        let font_h = (10 * dpi_y + 36) / 72;
        let font = make_font("Consolas", font_h, 400);
        let old_font = SelectObject(hdc, font as _);
        SetBkMode(hdc, TRANSPARENT as i32);
        SetTextColor(hdc, 0x0000_0000);

        let mut di: DOCINFOW = zeroed();
        di.cbSize = size_of::<DOCINFOW>() as i32;
        di.lpszDocName = doc_name.as_ptr();

        if StartDocW(hdc, &di) > 0 {
            let mut y = my;
            let mut page_open = StartPage(hdc) > 0;
            let flags = DT_LEFT | DT_WORDBREAK | DT_EXPANDTABS | DT_NOPREFIX;

            let mut blank = [b' ' as u16];
            let mut blank_rc = RECT { left: mx, top: 0, right: mx + print_w, bottom: 0 };
            let line_step = DrawTextW(hdc, blank.as_mut_ptr(), 1, &mut blank_rc, flags | DT_CALCRECT)
                .max(font_h);

            for line in text.split('\n') {
                let line = line.trim_end_matches('\r');
                if line.is_empty() {
                    if y + line_step > print_bottom && page_open {
                        EndPage(hdc);
                        page_open = StartPage(hdc) > 0;
                        y = my;
                    }
                    y += line_step;
                    continue;
                }

                let mut wide: Vec<u16> = line.encode_utf16().collect();
                let mut calc = RECT { left: mx, top: 0, right: mx + print_w, bottom: 0 };
                let h = DrawTextW(
                    hdc,
                    wide.as_mut_ptr(),
                    wide.len() as i32,
                    &mut calc,
                    flags | DT_CALCRECT,
                )
                .max(line_step);

                if y + h > print_bottom && y > my && page_open {
                    EndPage(hdc);
                    page_open = StartPage(hdc) > 0;
                    y = my;
                }

                if page_open {
                    let mut draw_rc = RECT {
                        left: mx,
                        top: y,
                        right: mx + print_w,
                        bottom: y + h,
                    };
                    DrawTextW(hdc, wide.as_mut_ptr(), wide.len() as i32, &mut draw_rc, flags);
                }
                y += h;
            }

            if page_open {
                EndPage(hdc);
            }
            EndDoc(hdc);
        }

        SelectObject(hdc, old_font);
        DeleteObject(font as _);
        DeleteDC(hdc);
    }

    if !pd.hDevMode.is_null() {
        GlobalFree(pd.hDevMode);
    }
    if !pd.hDevNames.is_null() {
        GlobalFree(pd.hDevNames);
    }
}

unsafe fn confirm_and_close_tab(state: &mut AppState, idx: usize) -> bool {
    let Some(tab) = state.tabs.get(idx) else {
        return true;
    };

    if state.tabs.len() == 1 {
        let msg = to_wide("Close the last tab and exit Slate?");
        let title = to_wide("Slate");
        if MessageBoxW(
            state.hwnd_main,
            msg.as_ptr(),
            title.as_ptr(),
            MB_YESNO | MB_ICONQUESTION,
        ) != IDYES
        {
            return false;
        }
    }

    if tab.dirty {
        let name = tab.title();
        let name = name.trim_start_matches("• ");
        let msg = to_wide(&format!("Save changes to {name}?"));
        let title = to_wide("Slate");
        let res = MessageBoxW(
            state.hwnd_main,
            msg.as_ptr(),
            title.as_ptr(),
            MB_YESNOCANCEL | MB_ICONQUESTION,
        );
        if res == IDCANCEL {
            return false;
        }
        if res == IDYES && !save_tab(state, idx, false) {
            return false;
        }
    }

    let removed = state.tabs.remove(idx);
    DestroyWindow(removed.edit);

    if state.tabs.is_empty() {
        DestroyWindow(state.hwnd_main);
    } else {
        let next = if idx < state.active {
            state.active - 1
        } else if idx == state.active {
            idx.min(state.tabs.len() - 1)
        } else {
            state.active
        };
        layout_children(state);
        switch_tab(state, next);
    }
    true
}

unsafe fn toggle_always_on_top(state: &mut AppState) {
    state.always_on_top = !state.always_on_top;
    let insert_after: HWND = if state.always_on_top {
        -1isize as HWND // HWND_TOPMOST
    } else {
        -2isize as HWND // HWND_NOTOPMOST
    };
    SetWindowPos(
        state.hwnd_main,
        insert_after,
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
    );
    let mut rc: RECT = zeroed();
    GetClientRect(state.hwnd_main, &mut rc);
    let status_rc = RECT {
        left: 0,
        top: rc.bottom - state.status_h(),
        right: rc.right,
        bottom: rc.bottom,
    };
    InvalidateRect(state.hwnd_main, &status_rc, 0);
}

unsafe fn toggle_line_endings(state: &mut AppState) {
    if let Some(tab) = state.tabs.get_mut(state.active) {
        tab.use_crlf = !tab.use_crlf;
        let mut rc: RECT = zeroed();
        GetClientRect(state.hwnd_main, &mut rc);
        let status_rc = RECT {
            left: 0,
            top: rc.bottom - state.status_h(),
            right: rc.right,
            bottom: rc.bottom,
        };
        InvalidateRect(state.hwnd_main, &status_rc, 0);
    }
}

unsafe fn adjust_alpha(state: &mut AppState, delta: i16) {
    state.alpha = (state.alpha as i16 + delta).clamp(64, 255) as u8;
    let ex = GetWindowLongW(state.hwnd_main, GWL_EXSTYLE);
    if state.alpha == 255 {
        if (ex & WS_EX_LAYERED as i32) != 0 {
            SetWindowLongW(state.hwnd_main, GWL_EXSTYLE, ex & !(WS_EX_LAYERED as i32));
        }
    } else {
        if (ex & WS_EX_LAYERED as i32) == 0 {
            SetWindowLongW(state.hwnd_main, GWL_EXSTYLE, ex | WS_EX_LAYERED as i32);
        }
        SetLayeredWindowAttributes(state.hwnd_main, 0, state.alpha, LWA_ALPHA);
    }
    InvalidateRect(state.hwnd_main, null(), 0);
}

unsafe fn adjust_font(state: &mut AppState, delta: i32) {
    let next = (state.edit_font_size + delta).clamp(9, 40);
    if next == state.edit_font_size {
        return;
    }
    state.edit_font_size = next;
    let new_font = make_font("Consolas", state.s(next), 400);
    let old = state.edit_font;
    state.edit_font = new_font;
    for tab in &state.tabs {
        SendMessageW(tab.edit, WM_SETFONT, new_font as WPARAM, 1);
    }
    if old != null_mut() {
        DeleteObject(old);
    }
    InvalidateRect(state.hwnd_main, null(), 0);
}

fn pt_in_rect(rc: &RECT, x: i32, y: i32) -> bool {
    x >= rc.left && x < rc.right && y >= rc.top && y < rc.bottom
}

fn menu_rects(state: &AppState) -> (RECT, RECT, RECT) {
    let top = state.tab_h();
    let bot = state.top_h();
    (
        RECT { left: state.s(8), top, right: state.s(50), bottom: bot },
        RECT { left: state.s(52), top, right: state.s(94), bottom: bot },
        RECT { left: state.s(96), top, right: state.s(142), bottom: bot },
    )
}

fn copy_all_rect(state: &AppState, win_w: i32) -> RECT {
    RECT {
        left: (win_w - state.s(82)).max(state.s(160)),
        top: state.tab_h() + state.s(2),
        right: (win_w - state.s(10)).max(state.s(220)),
        bottom: state.top_h() - state.s(2),
    }
}

unsafe fn copy_all_from_active(state: &mut AppState) {
    let Some(tab) = state.tabs.get(state.active) else {
        return;
    };
    let edit = tab.edit;
    if GetWindowTextLengthW(edit) <= 0 {
        return;
    }
    let mut start: u32 = 0;
    let mut end: u32 = 0;
    SendMessageW(
        edit,
        EM_GETSEL,
        &mut start as *mut u32 as WPARAM,
        &mut end as *mut u32 as LPARAM,
    );
    SendMessageW(edit, WM_SETREDRAW, 0, 0);
    SendMessageW(edit, EM_SETSEL, 0, -1);
    SendMessageW(edit, 0x0301 /* WM_COPY */, 0, 0);
    SendMessageW(edit, EM_SETSEL, start as WPARAM, end as LPARAM);
    SendMessageW(edit, WM_SETREDRAW, 1, 0);

    state.copied_feedback = true;
    SetTimer(state.hwnd_main, TIMER_COPY_FEEDBACK, 1500, None);
    let mut rc: RECT = zeroed();
    GetClientRect(state.hwnd_main, &mut rc);
    let menu_rc = RECT {
        left: 0,
        top: state.tab_h(),
        right: rc.right,
        bottom: state.top_h(),
    };
    InvalidateRect(state.hwnd_main, &menu_rc, 0);
}

unsafe fn line_ending_rect(state: &AppState, win_w: i32, win_h: i32) -> RECT {
    RECT {
        left: (win_w - state.s(195)).max(state.s(14)),
        top: win_h - state.status_h(),
        right: (win_w - state.s(75)).max(state.s(80)),
        bottom: win_h,
    }
}

unsafe fn hit_test_ui(state: &AppState, x: i32, y: i32, win_w: i32) -> HitZone {
    let tab_h = state.tab_h();
    let cap_w = state.cap_w();
    if y >= 0 && y < tab_h {
        if x >= win_w - cap_w {
            return HitZone::CapClose;
        }
        if x >= win_w - cap_w * 2 {
            return HitZone::CapMax;
        }
        if x >= win_w - cap_w * 3 {
            return HitZone::CapMin;
        }

        for (i, (tab_rc, close_rc)) in state.tab_rects.iter().enumerate() {
            if pt_in_rect(close_rc, x, y) {
                return HitZone::TabClose(i);
            }
            if pt_in_rect(tab_rc, x, y) {
                return HitZone::Tab(i);
            }
        }
        if pt_in_rect(&state.new_tab_rect, x, y) {
            return HitZone::NewTab;
        }
    }

    let (r_file, r_edit, r_view) = menu_rects(state);
    if pt_in_rect(&r_file, x, y) {
        return HitZone::MenuFile;
    }
    if pt_in_rect(&r_edit, x, y) {
        return HitZone::MenuEdit;
    }
    if pt_in_rect(&r_view, x, y) {
        return HitZone::MenuView;
    }
    if pt_in_rect(&copy_all_rect(state, win_w), x, y) {
        return HitZone::CopyAll;
    }

    let mut rc: RECT = zeroed();
    GetClientRect(state.hwnd_main, &mut rc);
    let win_h = rc.bottom - rc.top;
    if y >= win_h - state.status_h() && pt_in_rect(&line_ending_rect(state, win_w, win_h), x, y) {
        return HitZone::StatusLineEnding;
    }

    HitZone::None
}

unsafe fn show_popup_menu(state: &mut AppState, kind: HitZone) {
    let menu = CreatePopupMenu();
    let (r_file, r_edit, r_view) = menu_rects(state);
    let anchor = match kind {
        HitZone::MenuFile => {
            AppendMenuW(menu, MF_STRING, CMD_NEW_TAB, to_wide("New tab\tCtrl+T").as_ptr());
            AppendMenuW(menu, MF_STRING, CMD_OPEN, to_wide("Open...\tCtrl+O").as_ptr());

            let recent_menu = CreatePopupMenu();
            if state.recent_files.is_empty() {
                AppendMenuW(recent_menu, MF_STRING | MF_GRAYED, 0, to_wide("(Empty)").as_ptr());
            } else {
                for (i, p) in state.recent_files.iter().take(MAX_RECENT).enumerate() {
                    let name = p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Untitled");
                    let parent = p
                        .parent()
                        .and_then(|d| d.to_str())
                        .unwrap_or("");
                    let label = format!("{name}   ({parent})");
                    AppendMenuW(
                        recent_menu,
                        MF_STRING,
                        CMD_RECENT_BASE + i,
                        to_wide(&label).as_ptr(),
                    );
                }
                AppendMenuW(recent_menu, MF_SEPARATOR, 0, null());
                AppendMenuW(recent_menu, MF_STRING, CMD_CLEAR_RECENT, to_wide("Clear recent").as_ptr());
            }
            AppendMenuW(menu, MF_POPUP, recent_menu as usize, to_wide("Recent").as_ptr());

            AppendMenuW(menu, MF_STRING, CMD_SAVE, to_wide("Save\tCtrl+S").as_ptr());
            AppendMenuW(menu, MF_STRING, CMD_SAVE_AS, to_wide("Save as...\tCtrl+Shift+S").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, CMD_PRINT, to_wide("Print...\tCtrl+P").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, CMD_CLOSE_TAB, to_wide("Close tab\tCtrl+W").as_ptr());
            AppendMenuW(menu, MF_STRING, CMD_EXIT, to_wide("Exit").as_ptr());
            r_file
        }
        HitZone::MenuEdit => {
            AppendMenuW(menu, MF_STRING, CMD_UNDO, to_wide("Undo\tCtrl+Z").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, CMD_CUT, to_wide("Cut\tCtrl+X").as_ptr());
            AppendMenuW(menu, MF_STRING, CMD_COPY, to_wide("Copy\tCtrl+C").as_ptr());
            AppendMenuW(menu, MF_STRING, CMD_PASTE, to_wide("Paste\tCtrl+V").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, CMD_SELECT_ALL, to_wide("Select all\tCtrl+A").as_ptr());
            AppendMenuW(menu, MF_STRING, CMD_COPY_ALL, to_wide("Copy all\tCtrl+Shift+C").as_ptr());
            r_edit
        }
        HitZone::MenuView => {
            AppendMenuW(menu, MF_STRING, CMD_ZOOM_IN, to_wide("Zoom in\tCtrl++").as_ptr());
            AppendMenuW(menu, MF_STRING, CMD_ZOOM_OUT, to_wide("Zoom out\tCtrl+-").as_ptr());
            AppendMenuW(menu, MF_STRING, CMD_ZOOM_RESET, to_wide("Restore default zoom").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, CMD_ALPHA_UP, to_wide("More opaque\tAlt+Up").as_ptr());
            AppendMenuW(menu, MF_STRING, CMD_ALPHA_DOWN, to_wide("More transparent\tAlt+Down").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            let accent_menu = CreatePopupMenu();
            for (i, (name, _)) in ACCENTS.iter().enumerate() {
                let flag = MF_STRING | if i == state.accent_idx { MF_CHECKED } else { MF_UNCHECKED };
                AppendMenuW(accent_menu, flag, CMD_ACCENT_BASE + i, to_wide(name).as_ptr());
            }
            AppendMenuW(menu, MF_POPUP, accent_menu as usize, to_wide("Accent").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            let wrap_flag = MF_STRING | if state.word_wrap { MF_CHECKED } else { MF_UNCHECKED };
            AppendMenuW(menu, wrap_flag, CMD_WORD_WRAP, to_wide("Word wrap").as_ptr());
            let pin_flag = MF_STRING | if state.always_on_top { MF_CHECKED } else { MF_UNCHECKED };
            AppendMenuW(
                menu,
                pin_flag,
                CMD_ALWAYS_ON_TOP,
                to_wide("Always on top\tAlt+P").as_ptr(),
            );
            let eol_label = if state.tabs.get(state.active).map(|t| t.use_crlf).unwrap_or(true) {
                "Line endings: Windows (CRLF)  →  Switch to LF"
            } else {
                "Line endings: Unix (LF)  →  Switch to CRLF"
            };
            AppendMenuW(menu, MF_STRING, CMD_LINE_ENDINGS, to_wide(eol_label).as_ptr());
            let ctx_flag = MF_STRING
                | if is_context_menu_enabled() {
                    MF_CHECKED
                } else {
                    MF_UNCHECKED
                };
            AppendMenuW(
                menu,
                ctx_flag,
                CMD_CONTEXT_MENU,
                to_wide("Open with Slate (Right-Click Menu)").as_ptr(),
            );
            r_view
        }
        _ => {
            DestroyMenu(menu);
            return;
        }
    };

    let mut pt = POINT {
        x: anchor.left,
        y: anchor.bottom,
    };
    ClientToScreen(state.hwnd_main, &mut pt);
    TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_TOPALIGN, pt.x, pt.y, 0, state.hwnd_main, null());
    DestroyMenu(menu);
    state.hover = HitZone::None;
    InvalidateRect(state.hwnd_main, null(), 0);
}

unsafe fn compute_caret_status(edit: HWND) -> (usize, usize, usize) {
    let mut start: u32 = 0;
    let mut end: u32 = 0;
    SendMessageW(
        edit,
        EM_GETSEL,
        &mut start as *mut u32 as WPARAM,
        &mut end as *mut u32 as LPARAM,
    );
    let line_idx = SendMessageW(edit, EM_LINEFROMCHAR, end as WPARAM, 0).max(0) as usize;
    let line_start = SendMessageW(edit, EM_LINEINDEX, line_idx as WPARAM, 0).max(0) as usize;
    let col = (end as usize).saturating_sub(line_start) + 1;
    let chars = GetWindowTextLengthW(edit).max(0) as usize;
    (line_idx + 1, col, chars)
}

unsafe fn draw_text(hdc: HDC, text: &str, rc: &RECT, color: u32, flags: u32) {
    SetTextColor(hdc, color);
    let mut stack = [0u16; 128];
    let mut len = 0usize;
    let mut heap: Vec<u16> = Vec::new();
    for u in text.encode_utf16() {
        if heap.is_empty() && len < stack.len() {
            stack[len] = u;
            len += 1;
        } else {
            if heap.is_empty() {
                heap.extend_from_slice(&stack[..len]);
            }
            heap.push(u);
        }
    }
    let mut r = *rc;
    if heap.is_empty() {
        DrawTextW(hdc, stack.as_mut_ptr(), len as i32, &mut r, flags);
    } else {
        DrawTextW(hdc, heap.as_mut_ptr(), heap.len() as i32, &mut r, flags);
    }
}

unsafe fn paint_window(hdc: HDC, state: &AppState, paint_rc: &RECT) {
    let mut rc: RECT = zeroed();
    GetClientRect(state.hwnd_main, &mut rc);
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    let tab_h = state.tab_h();
    let top_h = state.top_h();
    let status_h = state.status_h();
    let cap_w = state.cap_w();

    let paint_top = paint_rc.top < top_h;
    let paint_body = paint_rc.top < h - status_h && paint_rc.bottom > tab_h;
    let paint_status = paint_rc.bottom > h - status_h;

    SetBkMode(hdc, TRANSPARENT as i32);
    let old_font = SelectObject(hdc, state.ui_font as _);

    if paint_top {
        let tab_bar_rc = RECT { left: 0, top: 0, right: w, bottom: tab_h };
        FillRect(hdc, &tab_bar_rc, state.brush_bar);
    }

    if paint_body {
        let body_rc = RECT {
            left: 0,
            top: tab_h,
            right: w,
            bottom: h - status_h,
        };
        FillRect(hdc, &body_rc, state.brush_editor);
    }

    if paint_status {
        let status_rc = RECT {
            left: 0,
            top: h - status_h,
            right: w,
            bottom: h,
        };
        FillRect(hdc, &status_rc, state.brush_bar);
    }

    // Subtle divider lines
    let old_pen = SelectObject(hdc, state.pen_border as _);
    if paint_top {
        MoveToEx(hdc, 0, top_h - 1, null_mut());
        LineTo(hdc, w, top_h - 1);
    }
    if paint_status {
        MoveToEx(hdc, 0, h - status_h, null_mut());
        LineTo(hdc, w, h - status_h);
    }
    SelectObject(hdc, old_pen);

    if paint_top {
        let stroke = (state.dpi / 96).max(1);
        let pen_muted = CreatePen(PS_SOLID, stroke, COL_MUTED);
        let pen_text = CreatePen(PS_SOLID, stroke, COL_TEXT);

        // Tabs
        for (i, (tab_rc, close_rc)) in state.tab_rects.iter().enumerate() {
            if i >= state.tabs.len() {
                break;
            }
            let is_active = i == state.active;
            let is_hover = state.hover == HitZone::Tab(i) || state.hover == HitZone::TabClose(i);

            if is_active || is_hover {
                let (br, pn) = if is_active {
                    (state.brush_editor, state.pen_editor)
                } else {
                    (state.brush_hover, state.pen_hover)
                };
                let op = SelectObject(hdc, pn as _);
                let ob = SelectObject(hdc, br as _);
                let rad = state.s(8);
                RoundRect(
                    hdc,
                    tab_rc.left,
                    tab_rc.top,
                    tab_rc.right,
                    tab_rc.bottom + state.s(6),
                    rad,
                    rad,
                );
                SelectObject(hdc, op);
                SelectObject(hdc, ob);

                if is_active {
                    let accent_rc = RECT {
                        left: tab_rc.left + state.s(10),
                        top: tab_rc.top,
                        right: tab_rc.right - state.s(10),
                        bottom: tab_rc.top + state.s(2).max(2),
                    };
                    FillRect(hdc, &accent_rc, state.brush_accent);
                }
            }

            let icon_sz = state.s(14);
            if i == 0 && state.app_icon != null_mut() {
                DrawIconEx(
                    hdc,
                    tab_rc.left + state.s(8),
                    tab_rc.top + (tab_rc.bottom - tab_rc.top - icon_sz) / 2,
                    state.app_icon,
                    icon_sz,
                    icon_sz,
                    0,
                    null_mut(),
                    DI_NORMAL,
                );
            }

            let text_left = if i == 0 && state.app_icon != null_mut() {
                tab_rc.left + state.s(28)
            } else {
                tab_rc.left + state.s(12)
            };
            let label_rc = RECT {
                left: text_left,
                top: tab_rc.top,
                right: close_rc.left - state.s(4),
                bottom: tab_rc.bottom,
            };
            let title = state.tabs[i].title();
            let col = if is_active { COL_TEXT } else { COL_MUTED };
            draw_text(
                hdc,
                &title,
                &label_rc,
                col,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );

            if is_active || is_hover {
                if state.hover == HitZone::TabClose(i) {
                    FillRect(hdc, close_rc, state.brush_hover);
                }
                let cx = (close_rc.left + close_rc.right) / 2;
                let cy = (close_rc.top + close_rc.bottom) / 2;
                let r = state.s(3);
                let old = SelectObject(hdc, pen_muted as _);
                MoveToEx(hdc, cx - r, cy - r, null_mut());
                LineTo(hdc, cx + r + 1, cy + r + 1);
                MoveToEx(hdc, cx + r, cy - r, null_mut());
                LineTo(hdc, cx - r - 1, cy + r + 1);
                SelectObject(hdc, old);
            }
        }

        // '+' New Tab button
        if state.hover == HitZone::NewTab {
            FillRect(hdc, &state.new_tab_rect, state.brush_hover);
        }
        {
            let cx = (state.new_tab_rect.left + state.new_tab_rect.right) / 2;
            let cy = (state.new_tab_rect.top + state.new_tab_rect.bottom) / 2;
            let r = state.s(5);
            let old = SelectObject(hdc, pen_muted as _);
            MoveToEx(hdc, cx - r, cy, null_mut());
            LineTo(hdc, cx + r + 1, cy);
            MoveToEx(hdc, cx, cy - r, null_mut());
            LineTo(hdc, cx, cy + r + 1);
            SelectObject(hdc, old);
        }

        // Window caption buttons
        let maximized = is_maximized(state.hwnd_main);
        let cap_btns = [
            (HitZone::CapMin, w - cap_w * 3),
            (HitZone::CapMax, w - cap_w * 2),
            (HitZone::CapClose, w - cap_w),
        ];
        let r = state.s(5);
        for (zone, left) in cap_btns {
            let brc = RECT {
                left,
                top: 0,
                right: left + cap_w,
                bottom: tab_h,
            };
            if state.hover == zone {
                let hbr = if zone == HitZone::CapClose {
                    state.brush_close_hover
                } else {
                    state.brush_hover
                };
                FillRect(hdc, &brc, hbr);
            }

            let cx = (brc.left + brc.right) / 2;
            let cy = (brc.top + brc.bottom) / 2;
            let old_pen = SelectObject(hdc, pen_text as _);
            let old_brush = SelectObject(hdc, GetStockObject(NULL_BRUSH as i32));

            match zone {
                HitZone::CapMin => {
                    MoveToEx(hdc, cx - r, cy, null_mut());
                    LineTo(hdc, cx + r + 1, cy);
                }
                HitZone::CapMax => {
                    if maximized {
                        let s2 = state.s(3);
                        Rectangle(hdc, cx - s2, cy - r, cx + r, cy + s2);
                        let fbr = if state.hover == zone {
                            state.brush_hover
                        } else {
                            state.brush_bar
                        };
                        let front = RECT { left: cx - r, top: cy - s2, right: cx + s2, bottom: cy + r };
                        FillRect(hdc, &front, fbr);
                        Rectangle(hdc, cx - r, cy - s2, cx + s2, cy + r);
                    } else {
                        Rectangle(hdc, cx - r, cy - r, cx + r, cy + r);
                    }
                }
                HitZone::CapClose => {
                    MoveToEx(hdc, cx - r, cy - r, null_mut());
                    LineTo(hdc, cx + r + 1, cy + r + 1);
                    MoveToEx(hdc, cx + r, cy - r, null_mut());
                    LineTo(hdc, cx - r - 1, cy + r + 1);
                }
                _ => {}
            }

            SelectObject(hdc, old_brush);
            SelectObject(hdc, old_pen);
        }

        // Menu items: File  Edit  View
        let (r_file, r_edit, r_view) = menu_rects(state);
        for (zone, mrc, label) in [
            (HitZone::MenuFile, r_file, "File"),
            (HitZone::MenuEdit, r_edit, "Edit"),
            (HitZone::MenuView, r_view, "View"),
        ] {
            if state.hover == zone {
                FillRect(hdc, &mrc, state.brush_hover);
            }
            draw_text(hdc, label, &mrc, COL_TEXT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }

        // Right-aligned quick 'Copy all' button
        let copy_rc = copy_all_rect(state, w);
        if state.hover == HitZone::CopyAll || state.copied_feedback {
            let op = SelectObject(hdc, state.pen_hover as _);
            let ob = SelectObject(hdc, state.brush_hover as _);
            let rad = state.s(6);
            RoundRect(hdc, copy_rc.left, copy_rc.top, copy_rc.right, copy_rc.bottom, rad, rad);
            SelectObject(hdc, op);
            SelectObject(hdc, ob);
        }
        let (copy_label, copy_col) = if state.copied_feedback {
            ("Copied!", state.accent_col())
        } else {
            ("Copy all", COL_MUTED)
        };
        draw_text(hdc, copy_label, &copy_rc, copy_col, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

        DeleteObject(pen_muted as _);
        DeleteObject(pen_text as _);
    }

    if paint_status {
        if let Some(tab) = state.tabs.get(state.active) {
            let (ln, col, chars) = compute_caret_status(tab.edit);
            let fmt = format_display_name(tab.path.as_deref());
            let left_info = format!("Ln {ln}, Col {col}     {chars} characters     {fmt}");
            let right_block_w = state.s(260);
            let pad = state.s(14);
            let left_rc = RECT {
                left: pad,
                top: h - status_h,
                right: (w - right_block_w).max(pad + 40),
                bottom: h,
            };
            draw_text(
                hdc,
                &left_info,
                &left_rc,
                COL_MUTED,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );

            let opacity_pct = ((state.alpha as f32 / 255.0) * 100.0).round() as i32;
            let eol_str = if tab.use_crlf { "Windows (CRLF)" } else { "Unix (LF)" };
            let pin_str = if state.always_on_top { "PIN  ·  " } else { "" };
            let right_info = format!("{pin_str}{opacity_pct}%     {eol_str}     UTF-8");
            let right_rc = RECT {
                left: (w - state.s(290)).max(pad),
                top: h - status_h,
                right: w - pad,
                bottom: h,
            };
            draw_text(
                hdc,
                &right_info,
                &right_rc,
                COL_MUTED,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
        }
    }

    SelectObject(hdc, old_font);
}

unsafe fn toggle_word_wrap(state: &mut AppState) {
    state.word_wrap = !state.word_wrap;
    let active_idx = state.active;
    for i in 0..state.tabs.len() {
        let old_edit = state.tabs[i].edit;
        let text = read_edit_text(old_edit);
        let dirty = state.tabs[i].dirty;
        let mut sel_start: u32 = 0;
        let mut sel_end: u32 = 0;
        SendMessageW(
            old_edit,
            EM_GETSEL,
            &mut sel_start as *mut u32 as WPARAM,
            &mut sel_end as *mut u32 as LPARAM,
        );
        let new_edit = create_edit(state);
        let wide = to_wide(&text);
        SetWindowTextW(new_edit, wide.as_ptr());
        SendMessageW(new_edit, EM_SETMODIFY, if dirty { 1 } else { 0 }, 0);
        SendMessageW(new_edit, EM_SETSEL, sel_start as WPARAM, sel_end as LPARAM);
        DestroyWindow(old_edit);
        state.tabs[i].edit = new_edit;
    }
    layout_children(state);
    switch_tab(state, active_idx);
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let margins = MARGINS {
                cxLeftWidth: 0,
                cxRightWidth: 0,
                cyTopHeight: 1,
                cyBottomHeight: 0,
            };
            let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
            let pref: u32 = 2; // DWMWCP_ROUND
            let _ = DwmSetWindowAttribute(hwnd, 33, &pref as *const u32 as *const _, 4);
            let dark: u32 = 1;
            let _ = DwmSetWindowAttribute(hwnd, 20, &dark as *const u32 as *const _, 4);
            let border_col: u32 = COL_BORDER;
            let _ = DwmSetWindowAttribute(hwnd, 34, &border_col as *const u32 as *const _, 4);

            let hinstance = GetModuleHandleW(null());
            let app_icon = load_embedded_icon();
            if app_icon != null_mut() {
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL as WPARAM, app_icon as LPARAM);
                SendMessageW(hwnd, WM_SETICON, ICON_BIG as WPARAM, app_icon as LPARAM);
            }

            let dpi = (GetDpiForWindow(hwnd) as i32).max(96);
            let ui_font = make_font("Segoe UI", (14 * dpi + 48) / 96, 400);
            let edit_font = make_font("Consolas", (15 * dpi + 48) / 96, 400);
            let accent_idx = load_accent_idx();
            let brush_bar = CreateSolidBrush(COL_BAR);
            let brush_editor = CreateSolidBrush(COL_EDITOR);
            let brush_hover = CreateSolidBrush(COL_HOVER);
            let brush_close_hover = CreateSolidBrush(COL_CLOSE_HOVER);
            let brush_accent = CreateSolidBrush(ACCENTS[accent_idx].1);
            let pen_border = CreatePen(PS_SOLID, 1, COL_BORDER);
            let pen_hover = CreatePen(PS_SOLID, 1, COL_HOVER);
            let pen_editor = CreatePen(PS_SOLID, 1, COL_EDITOR);

            let mut state = AppState {
                hinstance,
                hwnd_main: hwnd,
                dpi,
                app_icon,
                ui_font,
                edit_font,
                brush_bar,
                brush_editor,
                brush_hover,
                brush_close_hover,
                brush_accent,
                pen_border,
                pen_hover,
                pen_editor,
                accent_idx,
                edit_font_size: 15,
                alpha: 255,
                word_wrap: true,
                always_on_top: false,
                tabs: Vec::new(),
                active: 0,
                next_untitled: 1,
                next_edit_id: ID_EDIT_BASE,
                hover: HitZone::None,
                tracking_mouse: false,
                tab_rects: Vec::new(),
                new_tab_rect: zeroed(),
                copied_feedback: false,
                recent_files: load_recent_files(),
                dragging_tab: None,
                drag_start_x: 0,
                drag_moved: false,
                context_tab_idx: 0,
            };

            DragAcceptFiles(hwnd, 1);

            let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
            if args.is_empty() {
                add_tab(&mut state, None, None);
            } else {
                for p in args {
                    open_path(&mut state, p);
                }
                if state.tabs.is_empty() {
                    add_tab(&mut state, None, None);
                }
            }

            let ptr = Box::into_raw(Box::new(state));
            APP_PTR.with(|c| c.set(ptr));

            SetWindowPos(
                hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            0
        }

        WM_NCCALCSIZE => {
            if wparam != 0 {
                if is_maximized(hwnd) {
                    let params = &mut *(lparam as *mut NCCALCSIZE_PARAMS);
                    let dpi = GetDpiForWindow(hwnd).max(96);
                    let pad = GetSystemMetricsForDpi(SM_CXFRAME, dpi)
                        + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
                    params.rgrc[0].left += pad;
                    params.rgrc[0].top += pad;
                    params.rgrc[0].right -= pad;
                    params.rgrc[0].bottom -= pad;
                }
                0
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }

        WM_NCHITTEST => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let mut wr: RECT = zeroed();
            GetWindowRect(hwnd, &mut wr);

            if !is_maximized(hwnd) {
                let b = 6;
                let left = x < wr.left + b;
                let right = x >= wr.right - b;
                let top = y < wr.top + b;
                let bottom = y >= wr.bottom - b;
                match (left, right, top, bottom) {
                    (true, false, true, false) => return HTTOPLEFT as LRESULT,
                    (false, true, true, false) => return HTTOPRIGHT as LRESULT,
                    (true, false, false, true) => return HTBOTTOMLEFT as LRESULT,
                    (false, true, false, true) => return HTBOTTOMRIGHT as LRESULT,
                    (true, false, false, false) => return HTLEFT as LRESULT,
                    (false, true, false, false) => return HTRIGHT as LRESULT,
                    (false, false, true, false) => return HTTOP as LRESULT,
                    (false, false, false, true) => return HTBOTTOM as LRESULT,
                    _ => {}
                }
            }

            let cx = x - wr.left;
            let cy = y - wr.top;
            let win_w = wr.right - wr.left;
            let is_caption = with_app(|st| {
                cy >= 0 && cy < st.tab_h() && hit_test_ui(st, cx, cy, win_w) == HitZone::None
            })
            .unwrap_or(false);
            if is_caption {
                HTCAPTION as LRESULT
            } else {
                HTCLIENT as LRESULT
            }
        }

        WM_ERASEBKGND => 1,

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            with_app(|state| {
                let pw = (ps.rcPaint.right - ps.rcPaint.left).max(1);
                let ph = (ps.rcPaint.bottom - ps.rcPaint.top).max(1);
                let mem_dc = CreateCompatibleDC(hdc);
                let bmp = CreateCompatibleBitmap(hdc, pw, ph);
                let old_bmp = SelectObject(mem_dc, bmp as _);
                SetViewportOrgEx(mem_dc, -ps.rcPaint.left, -ps.rcPaint.top, null_mut());
                paint_window(mem_dc, state, &ps.rcPaint);
                SetViewportOrgEx(mem_dc, 0, 0, null_mut());
                BitBlt(
                    hdc,
                    ps.rcPaint.left,
                    ps.rcPaint.top,
                    pw,
                    ph,
                    mem_dc,
                    0,
                    0,
                    SRCCOPY,
                );
                SelectObject(mem_dc, old_bmp);
                DeleteObject(bmp as _);
                DeleteDC(mem_dc);
            });
            EndPaint(hwnd, &ps);
            0
        }

        WM_CTLCOLOREDIT => {
            let hdc = wparam as HDC;
            SetTextColor(hdc, COL_TEXT);
            SetBkColor(hdc, COL_EDITOR);
            with_app(|st| st.brush_editor as LRESULT).unwrap_or(0)
        }

        WM_SIZE => {
            with_app(|state| {
                layout_children(state);
            });
            InvalidateRect(hwnd, null(), 0);
            0
        }

        WM_DPICHANGED => {
            let new_dpi = (wparam & 0xFFFF) as i32;
            let suggested = &*(lparam as *const RECT);
            with_app(|state| {
                state.dpi = new_dpi.max(96);
                let old_ui = state.ui_font;
                let old_edit = state.edit_font;
                state.ui_font = make_font("Segoe UI", state.s(14), 400);
                state.edit_font = make_font("Consolas", state.s(state.edit_font_size), 400);
                for tab in &state.tabs {
                    SendMessageW(tab.edit, WM_SETFONT, state.edit_font as WPARAM, 1);
                }
                DeleteObject(old_ui);
                DeleteObject(old_edit);
                SetWindowPos(
                    hwnd,
                    null_mut(),
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                layout_children(state);
            });
            InvalidateRect(hwnd, null(), 0);
            0
        }

        WM_MOUSEMOVE => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            with_app(|state| {
                let mut rc: RECT = zeroed();
                GetClientRect(hwnd, &mut rc);
                let win_w = rc.right - rc.left;

                if let Some(cur_idx) = state.dragging_tab {
                    if (x - state.drag_start_x).abs() > state.s(6) {
                        state.drag_moved = true;
                    }
                    if state.drag_moved && cur_idx < state.tab_rects.len() {
                        SetCursor(LoadCursorW(null_mut(), IDC_SIZEWE));
                        let target = state
                            .tab_rects
                            .iter()
                            .enumerate()
                            .find_map(|(j, (trc, _))| {
                                if j < cur_idx && x < (trc.left + trc.right) / 2 {
                                    Some(j)
                                } else if j > cur_idx && x > (trc.left + trc.right) / 2 {
                                    Some(j)
                                } else {
                                    None
                                }
                            });
                        if let Some(new_idx) = target {
                            let tab = state.tabs.remove(cur_idx);
                            state.tabs.insert(new_idx, tab);
                            state.active = new_idx;
                            state.dragging_tab = Some(new_idx);
                            state.drag_start_x = x;
                            recompute_tab_rects(state, win_w);
                            let tab_rc = RECT {
                                left: 0,
                                top: 0,
                                right: rc.right,
                                bottom: state.tab_h(),
                            };
                            InvalidateRect(hwnd, &tab_rc, 0);
                        }
                    }
                    return;
                }

                if !state.tracking_mouse {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut tme);
                    state.tracking_mouse = true;
                }
                let next = hit_test_ui(state, x, y, win_w);
                if next != state.hover {
                    state.hover = next;
                    let top_rc = RECT {
                        left: 0,
                        top: 0,
                        right: rc.right,
                        bottom: state.top_h(),
                    };
                    InvalidateRect(hwnd, &top_rc, 0);
                }
            });
            0
        }

        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            with_app(|state| {
                if state.dragging_tab.take().is_some() {
                    state.drag_moved = false;
                    if msg == WM_LBUTTONUP {
                        ReleaseCapture();
                    }
                }
            });
            0
        }

        WM_MOUSELEAVE => {
            with_app(|state| {
                state.tracking_mouse = false;
                if state.hover != HitZone::None {
                    state.hover = HitZone::None;
                    let mut rc: RECT = zeroed();
                    GetClientRect(hwnd, &mut rc);
                    let top_rc = RECT {
                        left: 0,
                        top: 0,
                        right: rc.right,
                        bottom: state.top_h(),
                    };
                    InvalidateRect(hwnd, &top_rc, 0);
                }
            });
            0
        }

        WM_LBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            with_app(|state| {
                let mut rc: RECT = zeroed();
                GetClientRect(hwnd, &mut rc);
                match hit_test_ui(state, x, y, rc.right - rc.left) {
                    HitZone::Tab(i) => {
                        if i != state.active {
                            switch_tab(state, i);
                        } else if let Some(t) = state.tabs.get(i) {
                            SetFocus(t.edit);
                        }
                        state.dragging_tab = Some(i);
                        state.drag_start_x = x;
                        state.drag_moved = false;
                        SetCapture(hwnd);
                    }
                    HitZone::TabClose(i) => {
                        confirm_and_close_tab(state, i);
                    }
                    HitZone::NewTab => add_tab(state, None, None),
                    HitZone::CapMin => {
                        ShowWindow(hwnd, SW_SHOWMINIMIZED);
                    }
                    HitZone::CapMax => {
                        let cmd = if is_maximized(hwnd) { SW_RESTORE } else { SW_MAXIMIZE };
                        ShowWindow(hwnd, cmd);
                    }
                    HitZone::CapClose => {
                        SendMessageW(hwnd, WM_CLOSE, 0, 0);
                    }
                    zone @ (HitZone::MenuFile | HitZone::MenuEdit | HitZone::MenuView) => {
                        show_popup_menu(state, zone);
                    }
                    HitZone::CopyAll => {
                        copy_all_from_active(state);
                    }
                    HitZone::StatusLineEnding => {
                        toggle_line_endings(state);
                    }
                    HitZone::None => {}
                }
            });
            0
        }

        WM_MBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            with_app(|state| {
                let mut rc: RECT = zeroed();
                GetClientRect(hwnd, &mut rc);
                if let HitZone::Tab(i) | HitZone::TabClose(i) =
                    hit_test_ui(state, x, y, rc.right - rc.left)
                {
                    confirm_and_close_tab(state, i);
                }
            });
            0
        }

        WM_RBUTTONUP => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            with_app(|state| {
                let mut rc: RECT = zeroed();
                GetClientRect(hwnd, &mut rc);
                if let HitZone::Tab(i) | HitZone::TabClose(i) =
                    hit_test_ui(state, x, y, rc.right - rc.left)
                {
                    show_tab_context_menu(state, i);
                }
            });
            0
        }

        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let code = ((wparam >> 16) & 0xFFFF) as u32;

            if code == EN_CHANGE {
                let edit_hwnd = lparam as HWND;
                with_app(|state| {
                    if let Some(idx) = state.tabs.iter().position(|t| t.edit == edit_hwnd) {
                        let empty_untitled = state.tabs[idx].path.is_none()
                            && GetWindowTextLengthW(edit_hwnd) == 0;
                        let modified = if empty_untitled {
                            SendMessageW(edit_hwnd, EM_SETMODIFY, 0, 0);
                            false
                        } else {
                            SendMessageW(edit_hwnd, EM_GETMODIFY, 0, 0) != 0
                        };
                        let dirty_changed = state.tabs[idx].dirty != modified;
                        state.tabs[idx].dirty = modified;
                        let mut rc: RECT = zeroed();
                        GetClientRect(hwnd, &mut rc);
                        if dirty_changed {
                            let tab_rc = RECT {
                                left: 0,
                                top: 0,
                                right: rc.right,
                                bottom: state.tab_h(),
                            };
                            InvalidateRect(hwnd, &tab_rc, 0);
                        }
                        let status_rc = RECT {
                            left: 0,
                            top: rc.bottom - state.status_h(),
                            right: rc.right,
                            bottom: rc.bottom,
                        };
                        InvalidateRect(hwnd, &status_rc, 0);
                    }
                });
                return 0;
            }

            with_app(|state| match id {
                CMD_NEW_TAB => add_tab(state, None, None),
                CMD_OPEN => open_file_dialog(state),
                CMD_SAVE => {
                    let active = state.active;
                    save_tab(state, active, false);
                }
                CMD_SAVE_AS => {
                    let active = state.active;
                    save_tab(state, active, true);
                }
                CMD_PRINT => print_active_tab(state),
                CMD_CLOSE_TAB => {
                    let active = state.active;
                    confirm_and_close_tab(state, active);
                }
                CMD_EXIT => {
                    SendMessageW(hwnd, WM_CLOSE, 0, 0);
                }
                CMD_UNDO => {
                    if let Some(t) = state.tabs.get(state.active) {
                        SendMessageW(t.edit, 0x00C7 /* EM_UNDO */, 0, 0);
                    }
                }
                CMD_CUT => {
                    if let Some(t) = state.tabs.get(state.active) {
                        SendMessageW(t.edit, 0x0300 /* WM_CUT */, 0, 0);
                    }
                }
                CMD_COPY => {
                    if let Some(t) = state.tabs.get(state.active) {
                        SendMessageW(t.edit, 0x0301 /* WM_COPY */, 0, 0);
                    }
                }
                CMD_PASTE => {
                    if let Some(t) = state.tabs.get(state.active) {
                        SendMessageW(t.edit, 0x0302 /* WM_PASTE */, 0, 0);
                    }
                }
                CMD_SELECT_ALL => {
                    if let Some(t) = state.tabs.get(state.active) {
                        SendMessageW(t.edit, EM_SETSEL, 0, -1);
                    }
                }
                CMD_COPY_ALL => copy_all_from_active(state),
                CMD_ZOOM_IN => adjust_font(state, 2),
                CMD_ZOOM_OUT => adjust_font(state, -2),
                CMD_ZOOM_RESET => {
                    state.edit_font_size = 13;
                    adjust_font(state, 2);
                }
                CMD_ALPHA_UP => adjust_alpha(state, 15),
                CMD_ALPHA_DOWN => adjust_alpha(state, -15),
                CMD_WORD_WRAP => toggle_word_wrap(state),
                CMD_ALWAYS_ON_TOP => toggle_always_on_top(state),
                CMD_LINE_ENDINGS => toggle_line_endings(state),
                CMD_CONTEXT_MENU => toggle_context_menu(hwnd),
                CMD_TAB_CLOSE => {
                    let idx = state.context_tab_idx;
                    confirm_and_close_tab(state, idx);
                }
                CMD_TAB_CLOSE_OTHERS => {
                    let keep_idx = state.context_tab_idx;
                    if keep_idx < state.tabs.len() {
                        let keep_edit = state.tabs[keep_idx].edit;
                        loop {
                            let next_other = state.tabs.iter().position(|t| t.edit != keep_edit);
                            let Some(idx) = next_other else { break; };
                            if !confirm_and_close_tab(state, idx) {
                                break;
                            }
                        }
                    }
                }
                CMD_TAB_CLOSE_RIGHT => {
                    let anchor = state.context_tab_idx;
                    while state.tabs.len() > anchor + 1 {
                        if !confirm_and_close_tab(state, anchor + 1) {
                            break;
                        }
                    }
                }
                CMD_TAB_COPY_PATH => {
                    if let Some(path) = state
                        .tabs
                        .get(state.context_tab_idx)
                        .and_then(|t| t.path.as_ref())
                    {
                        copy_str_to_clipboard(hwnd, &path.to_string_lossy());
                    }
                }
                CMD_TAB_OPEN_FOLDER => {
                    if let Some(path) = state
                        .tabs
                        .get(state.context_tab_idx)
                        .and_then(|t| t.path.clone())
                    {
                        open_containing_folder(hwnd, &path);
                    }
                }
                n if (CMD_ACCENT_BASE..CMD_ACCENT_BASE + ACCENTS.len()).contains(&n) => {
                    set_accent(state, n - CMD_ACCENT_BASE);
                }
                CMD_CLEAR_RECENT => {
                    state.recent_files.clear();
                    save_recent_files(&state.recent_files);
                }
                n if (CMD_RECENT_BASE..CMD_RECENT_BASE + MAX_RECENT).contains(&n) => {
                    let r_idx = n - CMD_RECENT_BASE;
                    if let Some(path) = state.recent_files.get(r_idx).cloned() {
                        if path.exists() {
                            open_path(state, path);
                        } else {
                            state.recent_files.remove(r_idx);
                            save_recent_files(&state.recent_files);
                            let msg = to_wide("File no longer exists and was removed from Recent.");
                            let title = to_wide("Slate");
                            MessageBoxW(hwnd, msg.as_ptr(), title.as_ptr(), 0x30);
                        }
                    }
                }
                _ => {}
            });
            0
        }

        WM_DROPFILES => {
            let hdrop = wparam as HDROP;
            let count = DragQueryFileW(hdrop, 0xFFFF_FFFF, null_mut(), 0);
            with_app(|state| {
                let mut opened = 0usize;
                for i in 0..count {
                    let len = DragQueryFileW(hdrop, i, null_mut(), 0);
                    if len > 0 {
                        let mut buf = vec![0u16; (len + 1) as usize];
                        let copied = DragQueryFileW(hdrop, i, buf.as_mut_ptr(), len + 1);
                        let path = PathBuf::from(String::from_utf16_lossy(&buf[..copied as usize]));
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
            DragFinish(hdrop);
            SetForegroundWindow(hwnd);
            0
        }

        WM_TIMER => {
            if wparam == TIMER_COPY_FEEDBACK {
                KillTimer(hwnd, TIMER_COPY_FEEDBACK);
                with_app(|state| {
                    state.copied_feedback = false;
                    let mut rc: RECT = zeroed();
                    GetClientRect(hwnd, &mut rc);
                    let menu_rc = RECT {
                        left: 0,
                        top: state.tab_h(),
                        right: rc.right,
                        bottom: state.top_h(),
                    };
                    InvalidateRect(hwnd, &menu_rc, 0);
                });
            }
            0
        }

        WM_CLOSE => {
            let can_close = with_app(|state| {
                while let Some(dirty_idx) = state.tabs.iter().position(|t| t.dirty) {
                    switch_tab(state, dirty_idx);
                    if !confirm_and_close_tab(state, dirty_idx) {
                        return false;
                    }
                }
                true
            })
            .unwrap_or(true);
            if can_close {
                DestroyWindow(hwnd);
            }
            0
        }

        WM_DESTROY => {
            let ptr = APP_PTR.with(|c| c.replace(null_mut()));
            if !ptr.is_null() {
                let state = Box::from_raw(ptr);
                DeleteObject(state.ui_font);
                DeleteObject(state.edit_font);
                DeleteObject(state.brush_bar);
                DeleteObject(state.brush_editor);
                DeleteObject(state.brush_hover);
                DeleteObject(state.brush_close_hover);
                DeleteObject(state.brush_accent);
                DeleteObject(state.pen_border as _);
                DeleteObject(state.pen_hover as _);
                DeleteObject(state.pen_editor as _);
                if state.app_icon != null_mut() {
                    DestroyIcon(state.app_icon);
                }
            }
            PostQuitMessage(0);
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn handle_hotkey(msg: &MSG) -> bool {
    if msg.message != WM_KEYDOWN {
        return false;
    }

    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    let shift = GetKeyState(VK_SHIFT as i32) < 0;
    let alt = GetKeyState(VK_MENU as i32) < 0;
    let vk = msg.wParam as u32;

    if alt && (vk == 0x26 || vk == 0x28) {
        let delta = if vk == 0x26 { 15 } else { -15 };
        with_app(|state| adjust_alpha(state, delta));
        return true;
    }
    if alt && vk == 0x50 {
        with_app(|state| toggle_always_on_top(state));
        return true;
    }

    if !ctrl {
        return false;
    }

    with_app(|state| match vk {
        0x4E | 0x54 => {
            add_tab(state, None, None);
            true
        }
        0x57 => {
            let active = state.active;
            confirm_and_close_tab(state, active);
            true
        }
        0x4F => {
            open_file_dialog(state);
            true
        }
        0x50 => {
            print_active_tab(state);
            true
        }
        0x53 => {
            let active = state.active;
            save_tab(state, active, shift);
            true
        }
        0x41 => {
            if let Some(tab) = state.tabs.get(state.active) {
                SendMessageW(tab.edit, EM_SETSEL, 0, -1);
            }
            true
        }
        0x43 if shift => {
            copy_all_from_active(state);
            true
        }
        0x09 => {
            if state.tabs.len() > 1 {
                let len = state.tabs.len();
                let next = if shift {
                    (state.active + len - 1) % len
                } else {
                    (state.active + 1) % len
                };
                switch_tab(state, next);
            }
            true
        }
        0xBB | 0x6B => {
            adjust_font(state, 2);
            true
        }
        0xBD | 0x6D => {
            adjust_font(state, -2);
            true
        }
        _ => false,
    })
    .unwrap_or(false)
}

pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        enable_dark_uxtheme();
        let hinstance = GetModuleHandleW(null());
        let class_name = to_wide("SlateNotepadWin11");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let sys_dpi = (GetDpiForSystem() as i32).max(96);
        let init_w = (900 * sys_dpi + 48) / 96;
        let init_h = (580 * sys_dpi + 48) / 96;

        let title = to_wide("Slate");
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            init_w,
            init_h,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );

        ShowWindow(hwnd, SW_SHOW);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if !handle_hotkey(&msg) {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
                if msg.message == windows_sys::Win32::UI::WindowsAndMessaging::WM_KEYUP
                    || msg.message == windows_sys::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP
                {
                    with_app(|state| {
                        if let Some(t) = state.tabs.get(state.active) {
                            if msg.hwnd == t.edit {
                                let mut rc: RECT = zeroed();
                                GetClientRect(state.hwnd_main, &mut rc);
                                let status_rc = RECT {
                                    left: 0,
                                    top: rc.bottom - state.status_h(),
                                    right: rc.right,
                                    bottom: rc.bottom,
                                };
                                InvalidateRect(state.hwnd_main, &status_rc, 0);
                            }
                        }
                    });
                }
            }
        }
    }
}
