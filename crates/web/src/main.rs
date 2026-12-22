use leptos::mount::mount_to;
use oi_web::app::App;
use oi_web::dom::root_element;
use oi_web::panic_screen::install_panic_screen;
use oi_web::stores::init_theme;

fn main() {
    install_panic_screen();
    init_theme();
    if let Some(root) = root_element() {
        mount_to(root, App).forget();
    }
}
