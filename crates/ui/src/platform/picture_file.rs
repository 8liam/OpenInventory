//! Item pictures from the hosts the item data names.

use super::PictureError;
use image::{DynamicImage, ImageFormat};
use oi_server::http::{Fetch, FetchRequest};
use std::time::Duration;
use url::Url;

/// Steam's own hosts, and the public repository behind the item data.
const HOST_SUFFIX: &str = ".steamstatic.com";
const HOSTS: [&str; 1] = ["raw.githubusercontent.com"];
const FORMATS: [ImageFormat; 3] = [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP];
const TIMEOUT: Duration = Duration::from_secs(15);
const MAX_BYTES: usize = 8 * 1024 * 1024;

/// The picture at an allowed address. A redirect counts as no picture: the allowed host could name
/// any machine this one can reach.
pub async fn load(http: &dyn Fetch, address: &str) -> Result<DynamicImage, PictureError> {
    if !is_allowed(address) {
        return Err(PictureError::new("the picture is not on a known host"));
    }
    let request = FetchRequest::get(address.to_owned(), TIMEOUT).without_redirects();
    let answer = http.fetch(request).await.map_err(PictureError::new)?;
    if !answer.is_ok() {
        let status = answer.status;
        return Err(PictureError::new(format!("the host answered {status}")));
    }
    if answer.body.len() > MAX_BYTES {
        return Err(PictureError::new("the picture is too large"));
    }
    decode(&answer.body)
}

/// Only the public hosts item data points at. Item data comes from outside, and must not make this
/// app ask machines on the user's network.
fn is_allowed(address: &str) -> bool {
    let Ok(url) = Url::parse(address) else {
        return false;
    };
    let plain = url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none();
    plain
        && url
            .host_str()
            .is_some_and(|host| HOSTS.contains(&host) || host.ends_with(HOST_SUFFIX))
}

/// The format is what the bytes themselves show, whatever the host calls them. GPUI's build of the
/// decoder knows many more formats than pictures come in, so the rest are refused by name.
fn decode(bytes: &[u8]) -> Result<DynamicImage, PictureError> {
    let format = image::guess_format(bytes).map_err(PictureError::new)?;
    if !FORMATS.contains(&format) {
        return Err(PictureError::new(format!("{format:?} is not a picture")));
    }
    image::load_from_memory_with_format(bytes, format).map_err(PictureError::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;
    use futures::future::BoxFuture;
    use image::RgbaImage;
    use oi_server::http::{FetchError, FetchResponse, Redirects};
    use std::io::Cursor;
    use std::sync::Mutex;

    const ADDRESS: &str = "https://cdn.steamstatic.com/a.png";

    /// A host that gives everyone the same answer.
    struct OneAnswer {
        status: u16,
        body: Vec<u8>,
        asked: Mutex<Vec<FetchRequest>>,
    }

    impl OneAnswer {
        fn new(status: u16, body: Vec<u8>) -> Self {
            let asked = Mutex::default();
            Self {
                status,
                body,
                asked,
            }
        }
    }

    impl Fetch for OneAnswer {
        fn fetch(&self, request: FetchRequest) -> BoxFuture<'_, Result<FetchResponse, FetchError>> {
            self.asked.lock().unwrap().push(request);
            let answer = FetchResponse {
                status: self.status,
                url: String::new(),
                body: self.body.clone().into(),
            };
            Box::pin(std::future::ready(Ok(answer)))
        }
    }

    fn picture(format: ImageFormat) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        let pixels = DynamicImage::from(RgbaImage::new(3, 2)).to_rgb8();
        pixels.write_to(&mut bytes, format).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn a_picture_is_asked_for_without_redirects_and_only_a_success_is_one() {
        let host = OneAnswer::new(200, picture(ImageFormat::Png));
        let loaded = block_on(load(&host, ADDRESS)).unwrap();
        assert_eq!((loaded.width(), loaded.height()), (3, 2));
        assert_eq!(host.asked.lock().unwrap()[0].redirects, Redirects::Refuse);

        let moved = OneAnswer::new(302, picture(ImageFormat::Png));
        assert!(block_on(load(&moved, ADDRESS)).is_err());
    }

    #[test]
    fn a_picture_over_the_limit_is_refused() {
        let mut body = picture(ImageFormat::Png);
        // Decoders ignore what follows the picture, so only its size can be the reason.
        body.resize(MAX_BYTES, 0);
        assert!(block_on(load(&OneAnswer::new(200, body.clone()), ADDRESS)).is_ok());
        body.push(0);
        assert!(block_on(load(&OneAnswer::new(200, body), ADDRESS)).is_err());
    }

    #[test]
    fn nobody_is_asked_for_a_picture_on_another_host() {
        for allowed in [
            "https://community.akamai.steamstatic.com/economy/image/abc/128fx128f",
            ADDRESS,
            "https://raw.githubusercontent.com/ByMykel/counter-strike-image-tracker/main/a.png",
        ] {
            assert!(is_allowed(allowed), "{allowed}");
        }
        let host = OneAnswer::new(200, picture(ImageFormat::Png));
        for refused in [
            "http://cdn.steamstatic.com/a.png",
            "https://cdn.steamstatic.com:8443/a.png",
            "https://user@cdn.steamstatic.com/a.png",
            "https://evilsteamstatic.com/a.png",
            "https://cdn.steamstatic.com.evil.example/a.png",
            "https://127.0.0.1/a.png",
            "https://192.168.1.1/admin",
            "file:///etc/passwd",
            "/api/state",
            "",
        ] {
            assert!(block_on(load(&host, refused)).is_err(), "{refused}");
        }
        assert!(host.asked.lock().unwrap().is_empty());
    }

    #[test]
    fn the_format_comes_from_the_bytes_and_only_pictures_have_one() {
        for format in FORMATS {
            assert!(decode(&picture(format)).is_ok(), "{format:?}");
        }
        // The decoder reads GIFs too, so this one is refused for what it is.
        let gif = picture(ImageFormat::Gif);
        assert!(image::load_from_memory(&gif).is_ok());
        for other in [
            gif.as_slice(),
            b"<svg onload='x()'>",
            b"<!doctype html>",
            b"",
        ] {
            assert!(decode(other).is_err(), "{other:?}");
        }
    }
}
