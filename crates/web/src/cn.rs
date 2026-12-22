//! Class names: the one place that decides how classes are joined.

/// Joins class strings and lets a later Tailwind utility override an earlier one of the same
/// kind. Pass `""` for a class that does not apply.
///
/// Every class in `classes` has to appear in the source as a whole literal, because Tailwind finds
/// them by scanning the Rust files.
pub fn cn(classes: &[&str]) -> String {
    let mut joined = String::new();
    for class in classes.iter().filter(|class| !class.is_empty()) {
        if !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(class);
    }
    joined
}
