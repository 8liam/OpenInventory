/// A noun's singular and plural forms, e.g. `item` and `items`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PluralForms {
    pub one: &'static str,
    pub other: &'static str,
}
