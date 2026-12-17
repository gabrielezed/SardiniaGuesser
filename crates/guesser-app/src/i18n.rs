#[path = "catalog.rs"]
mod catalog;
use crate::*;
use catalog::*;
fn is_en(code: &str) -> bool {
    code.split(['-', '_'])
        .next()
        .is_some_and(|s| s.eq_ignore_ascii_case("en"))
}
pub fn english() -> bool {
    let p = consume_context::<Player>();
    let system = consume_context::<Signal<String>>();
    is_en(
        p.profile
            .read()
            .settings
            .language
            .as_deref()
            .unwrap_or(&system.read()),
    )
}
pub fn tr() -> &'static Text {
    if english() { &EN } else { &IT }
}
pub fn param(template: &str, value: impl std::fmt::Display) -> String {
    template.replace("{0}", &value.to_string())
}
pub fn decimal(s: String) -> String {
    if english() { s } else { s.replace('.', ",") }
}
pub fn percent(value: f64) -> String {
    decimal(format!("{value:.1}%"))
}
pub fn num(n: usize) -> String {
    let mut s = n.to_string();
    let mut i = s.len();
    while i > 3 {
        i -= 3;
        s.insert(i, if english() { ',' } else { '.' });
    }
    s
}
pub fn date(iso: &str) -> String {
    let Some(day) = iso.get(..10) else {
        return "—".into();
    };
    let parts: Vec<_> = day.split('-').collect();
    match parts.as_slice() {
        [y, m, d] if english() => format!("{m}/{d}/{y}"),
        [y, m, d] => format!("{d}/{m}/{y}"),
        _ => "—".into(),
    }
}
pub fn count_label(n: usize, regions: bool, borders: bool) -> String {
    let t = tr();
    let unit = match (regions, borders, n == 1) {
        (true, _, true) => t.region,
        (true, _, false) => t.many_regions,
        (_, true, true) => t.origin,
        (_, true, false) => t.origins,
        (_, _, true) => t.town,
        _ => t.many_towns,
    };
    format!("{} {unit}", num(n))
}
#[test]
fn fallback() {
    assert!(is_en("en-US"));
    assert!(!is_en("fr"));
    assert!(!is_en(""));
}
