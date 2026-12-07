fn main() {
    #[cfg(windows)]
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/slate.ico");
        res.set("ProductName", "Slate");
        res.set("FileDescription", "Slate - Lightweight tabbed notepad");
        res.compile().expect("Failed to compile Windows icon resource");
    }
}
