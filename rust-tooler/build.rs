fn main() {
    #[cfg(target_os = "windows")]
    {
        let ico = std::path::Path::new("../cpp-binary/Tooler.ico");
        if ico.exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon(ico.to_str().unwrap());
            res.set("ProductName", "Tooler");
            res.set("FileDescription", "Tooler - Modern Windows Utility & Tool Installer");
            res.set("CompanyName", "AFNAN");
            let _ = res.compile();
        }
    }
}
