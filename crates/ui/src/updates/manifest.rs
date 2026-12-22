//! Reads `latest.yml` and its siblings, which say what the newest release has.
//!
//! electron-builder wrote them for the Electron app, and `packaging/update-manifests.mjs` writes them
//! now. Both use a small part of YAML: `key: value` lines and one list of such lines. Anything else is
//! refused, so a file that was meant differently never installs something.

use super::config::{PACKAGE_LIMIT, PACKAGE_PREFIX};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use semver::Version;

const FILES: &str = "files";
const VERSION: &str = "version";
const MAX_NAME_LENGTH: usize = 120;

pub type Sha512 = [u8; 64];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    pub sha512: Sha512,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub version: Version,
    pub packages: Vec<Package>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    #[error("line {0} of the manifest cannot be read")]
    Line(usize),
    #[error("the manifest has no valid {0}")]
    Field(&'static str),
    #[error("{0:?} is not a name for a package")]
    Name(String),
}

/// The lines of one entry in the list of files.
#[derive(Default)]
struct Entry {
    url: Option<String>,
    sha512: Option<String>,
    size: Option<String>,
}

impl Entry {
    fn set(&mut self, key: &str, value: String) -> Result<(), ()> {
        let field = match key {
            "url" => &mut self.url,
            "sha512" => &mut self.sha512,
            "size" => &mut self.size,
            // `blockMapSize` and whatever else electron-builder adds.
            _ => return Ok(()),
        };
        set_once(field, value)
    }

    fn package(self) -> Result<Package, ManifestError> {
        let name = self.url.ok_or(ManifestError::Field("url"))?;
        if !is_package_name(&name) {
            return Err(ManifestError::Name(name));
        }
        let sha512 = self.sha512.and_then(|text| STANDARD.decode(text).ok());
        let sha512 = sha512.and_then(|bytes| Sha512::try_from(bytes).ok());
        let size = self.size.and_then(|text| text.parse().ok());
        Ok(Package {
            name,
            sha512: sha512.ok_or(ManifestError::Field("sha512"))?,
            size: size
                .filter(|size| (1..=PACKAGE_LIMIT).contains(size))
                .ok_or(ManifestError::Field("size"))?,
        })
    }
}

impl Manifest {
    pub fn read(text: &str) -> Result<Self, ManifestError> {
        let mut version = None;
        let mut entries: Vec<Entry> = Vec::new();
        let mut in_files = false;
        for (index, line) in text.lines().enumerate() {
            let refused = || ManifestError::Line(index + 1);
            let content = line.trim_start_matches(' ');
            if content.trim_end().is_empty() {
                continue;
            }
            if content.len() == line.len() {
                let (key, value) = pair(content).ok_or_else(refused)?;
                in_files = key == FILES;
                if key == VERSION {
                    set_once(&mut version, value).map_err(|()| refused())?;
                }
            } else if in_files {
                let content = match content.strip_prefix("- ") {
                    Some(first) => {
                        entries.push(Entry::default());
                        first
                    }
                    None => content,
                };
                let (key, value) = pair(content).ok_or_else(refused)?;
                let entry = entries.last_mut().ok_or_else(refused)?;
                entry.set(key, value).map_err(|()| refused())?;
            }
        }
        let version = version.and_then(|text| Version::parse(&text).ok());
        let version = version.filter(|version| version.pre.is_empty() && version.build.is_empty());
        let packages = entries.into_iter().map(Entry::package);
        Ok(Self {
            version: version.ok_or(ManifestError::Field(VERSION))?,
            packages: packages.collect::<Result<_, _>>()?,
        })
    }

    /// The one file with that ending.
    pub fn package(self, ending: &str) -> Option<Package> {
        let mut packages = self.packages.into_iter();
        packages.find(|package| package.name.ends_with(ending))
    }
}

fn set_once(field: &mut Option<String>, value: String) -> Result<(), ()> {
    match field.replace(value) {
        None => Ok(()),
        Some(_) => Err(()),
    }
}

/// `key: value`, where the value may be in quotes or empty.
fn pair(line: &str) -> Option<(&str, String)> {
    let (key, value) = line.split_once(':')?;
    let is_key = !key.is_empty() && key.bytes().all(|byte| byte.is_ascii_alphanumeric());
    if !is_key || !(value.is_empty() || value.starts_with(' ')) {
        return None;
    }
    let value = value.trim();
    let value = match value.strip_prefix('\'') {
        Some(rest) => rest.strip_suffix('\'')?,
        None => value,
    };
    // Quotes inside of quotes, and everything YAML gives a meaning of its own.
    let has_meaning = |c| {
        matches!(
            c,
            '\'' | '"' | '#' | '&' | '*' | '!' | '|' | '>' | '{' | '['
        )
    };
    (!value.contains(has_meaning)).then(|| (key, value.to_owned()))
}

/// Whether it can be a file in our folder and the end of an address, and nothing more than that.
fn is_package_name(name: &str) -> bool {
    name.starts_with(PACKAGE_PREFIX)
        && name.len() <= MAX_NAME_LENGTH
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOWS: &str = include_str!("../../tests/updates/v0.11.0/latest.yml");
    const LINUX: &str = include_str!("../../tests/updates/v0.11.0/latest-linux.yml");
    const MAC: &str = include_str!("../../tests/updates/v0.11.0/latest-mac.yml");

    fn sums(package: &Package) -> String {
        STANDARD.encode(package.sha512)
    }

    #[test]
    fn it_reads_what_electron_builder_wrote_for_a_release() {
        let windows = Manifest::read(WINDOWS).unwrap();
        assert_eq!(windows.version, Version::new(0, 11, 0));
        let package = windows.package(".exe").unwrap();
        assert_eq!(package.name, "OpenInventory-0.11.0-win-x64.exe");
        assert_eq!(package.size, 127_848_606);
        assert_eq!(
            sums(&package),
            "P3nbfsyDOpZM+Sp6lwYUrZJyPGyU40PbOqsXrmSg06GR/ePqaTeV9XSzI7FPIVzkXPJBo6rrd9HH8wnm8jKpmg=="
        );

        let linux = Manifest::read(LINUX).unwrap();
        let package = linux.package(".AppImage").unwrap();
        assert_eq!(package.name, "OpenInventory-0.11.0-linux-x86_64.AppImage");
        assert_eq!(package.size, 133_192_100);

        let mac = Manifest::read(MAC).unwrap();
        let names: Vec<_> = mac.packages.iter().map(|package| &*package.name).collect();
        assert_eq!(
            names,
            [
                "OpenInventory-0.11.0-mac-x64.zip",
                "OpenInventory-0.11.0-mac-arm64.zip",
                "OpenInventory-0.11.0-mac-x64.dmg",
                "OpenInventory-0.11.0-mac-arm64.dmg",
            ]
        );
        assert!(mac.package(".exe").is_none());
    }

    #[test]
    fn a_name_that_is_more_than_a_name_is_refused() {
        for name in [
            "../OpenInventory-1.0.0-win-x64.exe",
            "OpenInventory-/../../evil.exe",
            "OpenInventory-..\\..\\evil.exe",
            "/tmp/OpenInventory-1.0.0.exe",
            "C:OpenInventory-1.0.0.exe",
            "https://example.com/OpenInventory-1.0.0.exe",
            "OpenInventory-1.0.0.exe?raw=1",
            "OpenInventory-1.0.0.exe:stream",
            "OpenInventory-%2e%2e.exe",
            "OpenInventory-1 .exe",
            "evil.exe",
            "CON",
            "",
        ] {
            let text = WINDOWS.replace(
                "url: OpenInventory-0.11.0-win-x64.exe",
                &format!("url: {name}"),
            );
            assert_ne!(text, WINDOWS);
            assert!(Manifest::read(&text).is_err(), "{name:?}");
        }
        let long = format!("OpenInventory-{}.exe", "a".repeat(200));
        assert!(!is_package_name(&long));
    }

    #[test]
    fn only_a_finished_version_counts() {
        for version in ["0.11", "v0.11.0", "0.11.0-beta.1", "0.11.0+1", "latest", ""] {
            let text = WINDOWS.replace("version: 0.11.0", &format!("version: {version}"));
            assert_ne!(text, WINDOWS);
            assert_eq!(Manifest::read(&text), Err(ManifestError::Field("version")));
        }
    }

    #[test]
    fn what_cannot_be_checked_is_refused() {
        let size = "size: 127848606";
        let sum = "    sha512: P3nbfsyDOpZM+Sp6lwYUrZJyPGyU40PbOqsXrmSg06GR";
        let replaced = [
            WINDOWS.replace(size, "size: 0"),
            WINDOWS.replace(size, "size: 9999999999999"),
            WINDOWS.replace(size, "size: -1"),
            WINDOWS.replace(size, "blockMapSize: 1"),
            WINDOWS.replace(sum, "    sha512: P3nb"),
            WINDOWS.replace("    sha512", "    sha2"),
        ];
        for text in replaced {
            assert_ne!(text, WINDOWS);
            assert!(Manifest::read(&text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_file_that_is_not_the_plain_kind_is_refused() {
        let twice = format!("{WINDOWS}version: 9.9.9\n");
        assert_eq!(Manifest::read(&twice), Err(ManifestError::Line(9)));
        for text in [
            "<!DOCTYPE html>",
            "Not Found",
            "",
            "version: &a 1.0.0",
            "files:\n    url: OpenInventory-1.exe\n",
        ] {
            assert!(Manifest::read(text).is_err(), "{text:?}");
        }
    }
}
