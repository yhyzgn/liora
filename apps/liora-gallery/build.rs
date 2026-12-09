#[path = "../../scripts/icon_bundle_build.rs"]
mod icon_bundle_build;
#[path = "../../crates/liora-core/src/locales_codegen.rs"]
mod locales_codegen;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    icon_bundle_build::run()?;

    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../packaging/icons/liora-gallery.ico");
        res.set("FileDescription", "Liora Gallery");
        res.set("ProductName", "Liora Gallery");
        res.set("CompanyName", "Liora Contributors");
        res.set("OriginalFilename", "liora-gallery.exe");
        res.compile()?;
    }

    locales_codegen::generate_locales_from_package("liora_core::Locales");
    Ok(())
}
