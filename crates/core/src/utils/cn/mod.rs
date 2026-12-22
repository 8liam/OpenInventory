//! Class names: `clsx` and `tailwind-merge` in one call.
//!
//! The `tailwind_fuse` crate was tried first. It disagreed with tailwind-merge on classes this app
//! uses (it keeps both `outline` and `outline-1`, and repeats `@container`), so the merger here
//! is a port of tailwind-merge itself.
//!
//! Ported from tailwind-merge by Dany Castillo, MIT. See `CREDITS.md`.

mod checks;
mod conflicts;
mod lookup;
mod merge;
mod rules;
#[cfg(test)]
mod tests;

/// Something that can contribute classes: text, or an `Option` that contributes nothing when
/// empty (`is_active.then_some("font-medium")`).
pub trait ClassValue {
    fn add_to(&self, classes: &mut String);
}

impl ClassValue for str {
    fn add_to(&self, classes: &mut String) {
        if !classes.is_empty() {
            classes.push(' ');
        }
        classes.push_str(self);
    }
}

impl ClassValue for String {
    fn add_to(&self, classes: &mut String) {
        self.as_str().add_to(classes);
    }
}

impl<T: ClassValue + ?Sized> ClassValue for &T {
    fn add_to(&self, classes: &mut String) {
        (**self).add_to(classes);
    }
}

impl<T: ClassValue> ClassValue for Option<T> {
    fn add_to(&self, classes: &mut String) {
        if let Some(value) = self {
            value.add_to(classes);
        }
    }
}

/// Joins class values and drops the classes a later one overrides. The [`cn!`](crate::cn) macro
/// reads better at a call site.
pub fn cn(values: &[&dyn ClassValue]) -> String {
    let mut classes = String::new();
    for value in values {
        value.add_to(&mut classes);
    }
    merge::merge(&classes)
}

/// `cn!(BASE, is_active.then_some(ACTIVE), class)`: later classes win over earlier ones that set
/// the same property.
#[macro_export]
macro_rules! cn {
    ($($value:expr),* $(,)?) => {
        $crate::utils::cn::cn(&[$(&$value as &dyn $crate::utils::cn::ClassValue),*])
    };
}
