//! The built web app.

use std::io;
use std::path::{Component, Path, PathBuf};

use axum::http::header::CONTENT_SECURITY_POLICY;
use axum::http::{HeaderValue, StatusCode};
use axum::response::Response;
use bytes::Bytes;
use tokio::fs;

use super::config::{ASSETS_FOLDER, INDEX_FILE};
use super::failure::ApiFailure;
use super::page_policy::policy_for;
use super::respond::Encoding;
use crate::blocking;
use crate::config::{
    DEFAULT_CONTENT_TYPE, HTML_CONTENT_TYPE, IMMUTABLE_CACHE, MIME_TYPES, NO_CACHE,
    STATIC_NOT_FOUND_BODY, TEXT_PLAIN,
};

/// The path inside the web folder that a URL path names. It is taken as written, so an encoded
/// `../` is only an odd file name. `None` when a part of it could lead elsewhere, which is up to
/// the platform: `C:` and `\` mean something on Windows.
fn relative_path(url_path: &str) -> Option<PathBuf> {
    let mut path = PathBuf::new();
    for part in url_path.split('/').filter(|part| !part.is_empty()) {
        let mut components = Path::new(part).components();
        match (components.next(), components.next()) {
            (Some(Component::Normal(name)), None) if name == part => path.push(name),
            _ => return None,
        }
    }
    if url_path.ends_with('/') {
        // Kept, so that a file does not answer for a folder of its name.
        path.push("");
    }
    Some(path)
}

fn content_type_of(file: &Path) -> &'static str {
    let extension = file.extension().unwrap_or_default().to_string_lossy();
    let extension = format!(".{}", extension.to_lowercase());
    MIME_TYPES
        .iter()
        .find(|(known, _)| *known == extension)
        .map_or(DEFAULT_CONTENT_TYPE, |(_, content_type)| content_type)
}

/// What to send for a URL path, relative to the web folder. `None` when there is no such file.
async fn resolve(web_dir: &Path, url_path: &str) -> Option<PathBuf> {
    if let Some(path) = relative_path(url_path)
        && let Ok(found) = fs::metadata(web_dir.join(&path)).await
    {
        return Some(if found.is_dir() {
            path.join(INDEX_FILE)
        } else {
            path
        });
    }
    // A missing file (has an extension) is a real 404; extensionless routes fall back to the
    // app's shell.
    let is_route = Path::new(url_path).extension().is_none();
    is_route.then(|| PathBuf::from(INDEX_FILE))
}

pub(super) async fn answer(
    web_dir: &Path,
    url_path: &str,
    encoding: &Encoding,
) -> Result<Response, ApiFailure> {
    let Some(path) = resolve(web_dir, url_path).await else {
        let body = STATIC_NOT_FOUND_BODY.into();
        return Ok(encoding
            .body(StatusCode::NOT_FOUND, TEXT_PLAIN, Some(NO_CACHE), body)
            .await);
    };
    let body = Bytes::from(fs::read(web_dir.join(&path)).await?);
    let content_type = content_type_of(&path);
    let cache = if path.starts_with(ASSETS_FOLDER) {
        IMMUTABLE_CACHE
    } else {
        NO_CACHE
    };
    let page = body.clone();
    let mut response = encoding
        .body(StatusCode::OK, content_type, Some(cache), body)
        .await;
    if content_type == HTML_CONTENT_TYPE {
        let policy = blocking::run(move || policy_for(&page)).await?;
        let policy = HeaderValue::try_from(policy).map_err(io::Error::other)?;
        response
            .headers_mut()
            .insert(CONTENT_SECURITY_POLICY, policy);
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_stays_inside_the_web_folder() {
        assert_eq!(relative_path("/a//b.js"), Some(PathBuf::from("a/b.js")));
        assert_eq!(relative_path("/..%2fb"), Some(PathBuf::from("..%2fb")));
        for climbing in ["/..", "/a/../../b", "/../b", "/."] {
            assert_eq!(relative_path(climbing), None, "{climbing}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_drives_and_separators_are_refused() {
        for climbing in ["/C:", "/C:/x", "/a\\..\\..\\b", "/\\\\host\\share"] {
            assert_eq!(relative_path(climbing), None, "{climbing}");
        }
    }

    #[test]
    fn types_go_by_the_extension_in_any_case() {
        let type_of = |name| content_type_of(Path::new(name));
        assert_eq!(type_of("app-1a2b_bg.wasm"), "application/wasm");
        assert_eq!(type_of("ROBOTS.TXT"), "text/plain; charset=utf-8");
        assert_eq!(type_of("data.bin"), "application/octet-stream");
        assert_eq!(type_of("html"), "application/octet-stream");
    }
}
