use std::time::SystemTime;

pub fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let head: String = text.chars().take(max.saturating_sub(1)).collect();
    format!("{head}…")
}

pub fn format_size(bytes: u64, unit: &str) -> String {
    const STEP: f64 = 1000.0;
    let prefixes = ["", "K", "M", "G", "T"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= STEP && i < prefixes.len() - 1 {
        v /= STEP;
        i += 1;
    }
    if i == 0 { format!("{bytes} {unit}") } else { format!("{v:.1} {}{unit}", prefixes[i]) }
}

pub fn format_date(t: Option<SystemTime>) -> String {
    match t {
        Some(t) => chrono::DateTime::<chrono::Local>::from(t).format("%d/%m/%Y %H:%M").to_string(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_uses_decimal_prefixes() {
        assert_eq!(format_size(6, "o"), "6 o");
        assert_eq!(format_size(123_456, "o"), "123.5 Ko");
        assert_eq!(format_size(5_000_000_000, "B"), "5.0 GB");
    }

    #[test]
    fn truncate_adds_ellipsis_only_when_needed() {
        assert_eq!(truncate("court", 10), "court");
        assert_eq!(truncate("abcdefghij", 5), "abcd…");
    }
}
