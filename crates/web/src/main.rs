use leptos::mount::mount_to;
use oi_web::app::App;
use oi_web::dom::root_element;

fn main() {
    if let Some(root) = root_element() {
        mount_to(root, App).forget();
    }
}
