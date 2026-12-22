//! Puts the icon, the version and the manifest into the Windows program.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(windows)]
    windows::embed();
}

#[cfg(windows)]
mod windows {
    use std::path::Path;
    use std::{env, fs};

    const VERSION: &str = "OPENINVENTORY_VERSION";
    const RESOURCES: [&str; 2] = ["packaging/icons/icon.ico", "packaging/windows/app.manifest"];

    /// GPUI gives the window the icon with the number 1.
    pub fn embed() {
        println!("cargo:rerun-if-env-changed={VERSION}");
        let own = env::var("CARGO_PKG_VERSION").unwrap_or_default();
        let version = env::var(VERSION).unwrap_or(own);
        let folder = env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        let [icon, manifest] = RESOURCES.map(|file| {
            println!("cargo:rerun-if-changed={file}");
            format!("{folder}/{file}").replace('\\', "/")
        });
        let numbers = version.replace('.', ",");
        let script = format!(
            r#"1 ICON "{icon}"
1 24 "{manifest}"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILEOS 0x40004
FILETYPE 0x1
{{
  BLOCK "StringFileInfo"
  {{
    BLOCK "040904B0"
    {{
      VALUE "CompanyName", "8liam"
      VALUE "FileDescription", "OpenInventory"
      VALUE "FileVersion", "{version}"
      VALUE "LegalCopyright", "Copyright (c) 2026 8liam"
      VALUE "OriginalFilename", "OpenInventory.exe"
      VALUE "ProductName", "OpenInventory"
      VALUE "ProductVersion", "{version}"
    }}
  }}
  BLOCK "VarFileInfo"
  {{
    VALUE "Translation", 0x409, 1200
  }}
}}
"#
        );
        let out = env::var("OUT_DIR").unwrap_or_default();
        let file = Path::new(&out).join("app.rc");
        if let Err(error) = fs::write(&file, script) {
            println!("cargo::error=cannot write {}: {error}", file.display());
            return;
        }
        let compiled = embed_resource::compile(&file, embed_resource::NONE);
        if let Err(error) = compiled.manifest_required() {
            println!("cargo::error={error}");
        }
    }
}
