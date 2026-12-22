use super::MetricTone;

pub const fn tone_class(tone: MetricTone) -> &'static str {
    match tone {
        MetricTone::Neutral => "text-muted-foreground",
        MetricTone::Positive => "text-success",
        MetricTone::Negative => "text-destructive",
    }
}
