/// What Node's `fetch` sends. The hosts here have only ever seen this one, and at least one sits
/// behind a filter that may turn an unknown or missing agent away.
pub(super) const USER_AGENT: &str = "node";
/// Redirects followed before giving up, as `fetch` does.
pub(super) const MAX_REDIRECTS: usize = 20;
