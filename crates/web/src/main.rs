use leptos::mount::mount_to;
use oi_web::app::App;
use oi_web::dom::root_element;
use oi_web::stores::init_theme;

fn main() {
    init_theme();
    if let Some(root) = root_element() {
        mount_to(root, App).forget();
    }
}
