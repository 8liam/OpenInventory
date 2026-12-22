//! Pure helpers with no domain knowledge.

pub mod cn;
pub mod color_distance;
pub mod contrast;
pub mod css_color;
pub mod format;
pub mod js_number;
pub mod plural_types;
pub mod radio_group_config;
pub mod random_id_config;
mod string_enum;

pub(crate) use string_enum::string_enum;
