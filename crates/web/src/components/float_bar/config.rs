use oi_core::items::float_bar_types::WearBandId;

pub const LABEL: &str = "Float";
pub const RANGE_LABEL: &str = "Skin range";

pub fn range_aria_label(min: &str, max: &str) -> String {
    format!("Skin range {min} to {max}")
}

/// Wear zones are grey steps drawn to scale, cleanest first. Float is content, never the accent.
pub const fn band_class(band: WearBandId) -> &'static str {
    match band {
        WearBandId::FactoryNew => "h-full shrink-0 bg-fill-1",
        WearBandId::MinimalWear => "h-full shrink-0 bg-fill-2",
        WearBandId::FieldTested => "h-full shrink-0 bg-fill-3",
        WearBandId::WellWorn => "h-full shrink-0 bg-fill-4",
        WearBandId::BattleScarred => "h-full shrink-0 bg-fill-5",
    }
}

pub const ROOT_CLASS: &str = "flex flex-col gap-1";
pub const TRACK_CLASS: &str = "relative flex h-3 w-full";
pub const CLIP_CLASS: &str = "absolute inset-0 flex gap-px overflow-hidden bg-card";
/// Outside this skin's float range: hatched, as on the spec sheet.
pub const DIM_CLASS: &str = "absolute inset-y-0 bg-card [background-image:repeating-linear-gradient(135deg,var(--control-border)_0_1px,transparent_1px_5px)]";
pub const RANGE_CLASS: &str = "absolute inset-y-0 border-x border-foreground";
pub const MARKER_CLASS: &str =
    "absolute -top-1.5 -bottom-1.5 w-[3px] -translate-x-1/2 border-x border-card bg-foreground";
pub const LABELS_CLASS: &str = "flex w-full font-mono text-[10px] leading-3 text-muted-foreground";
pub const LABEL_CELL_CLASS: &str = "shrink-0 overflow-hidden text-center";
