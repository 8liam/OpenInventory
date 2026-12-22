//! Pure helpers with no domain knowledge.

pub mod cn;
pub mod color_distance;
pub mod contrast;
pub mod css_color;
pub mod format;
pub mod iso_date;
pub mod js_number;
pub mod js_text;
pub mod plural;
pub mod plural_types;
pub mod radio_group;
pub mod radio_group_config;
pub mod random_id;
pub mod random_id_config;
pub mod smooth_path;
mod string_enum;

pub(crate) use string_enum::string_enum;
