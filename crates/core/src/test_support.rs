//! Reads the output recorded from the TypeScript by `scripts/goldens/presentation.ts`.

use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;
use serde::de::DeserializeOwned;

pub(crate) fn repo_file(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

pub(crate) fn load_golden<T: DeserializeOwned>(name: &str) -> T {
    let path = format!("fixtures/golden/{name}.json");
    serde_json::from_str(&repo_file(&path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Room for the last bits of `pow` and `cbrt`, which differ between maths libraries.
const FLOAT_TOLERANCE: f64 = 1e-12;

#[track_caller]
pub(crate) fn assert_close(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= FLOAT_TOLERANCE,
        "{label}: {actual} is not {expected}"
    );
}

#[derive(Deserialize)]
pub(crate) struct ColorPair {
    pub color: String,
    pub other: String,
    pub contrast: f64,
    #[serde(rename = "deltaE")]
    pub delta_e: f64,
    pub oklab: [f64; 3],
    pub hex: String,
    pub deuteranopia: String,
    pub protanopia: String,
    pub darkened: String,
}

#[derive(Deserialize)]
pub(crate) struct Dataset {
    pub theme: String,
    pub palette: String,
}

/// What `applyTheme` did to the root element.
#[derive(Deserialize)]
pub(crate) struct AppliedTheme {
    pub palette: String,
    pub scheme: String,
    pub writes: Vec<(String, Option<String>)>,
    pub dataset: Dataset,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ThemeGolden {
    pub names: Vec<(String, String)>,
    pub themes: Vec<AppliedTheme>,
    pub data_colors: Vec<(String, String)>,
    pub categorical: Vec<String>,
    pub wear: Vec<String>,
    pub parsed: Vec<(String, [f64; 3], f64)>,
    pub rejected: Vec<(String, String)>,
    pub pairs: Vec<ColorPair>,
    pub mixed: Vec<(String, String, f64, String)>,
}

pub(crate) fn theme_golden() -> &'static ThemeGolden {
    static GOLDEN: OnceLock<ThemeGolden> = OnceLock::new();
    GOLDEN.get_or_init(|| load_golden("theme"))
}
