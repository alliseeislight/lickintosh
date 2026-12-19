use std::collections::HashMap;

pub struct I18n {
    map: HashMap<String, String>,
    english: bool,
}

fn english_from_env() -> bool {
    for key in ["LICKINTOSH_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(key) {
            if !v.is_empty() {
                return !v.to_lowercase().starts_with("fr");
            }
        }
    }
    false
}

impl I18n {
    pub fn new() -> Self {
        let mut i = Self { map: HashMap::new(), english: english_from_env() };
        i.add(include_str!("../assets/i18n/fr.json"), include_str!("../assets/i18n/en.json"));
        i
    }

    pub fn add(&mut self, fr: &str, en: &str) {
        let source = if self.english { en } else { fr };
        if let Ok(serde_json::Value::Object(m)) = serde_json::from_str(source) {
            for (k, v) in m {
                if let Some(s) = v.as_str() {
                    self.map.insert(k, s.to_string());
                }
            }
        }
    }

    pub fn with(mut self, fr: &str, en: &str) -> Self {
        self.add(fr, en);
        self
    }

    pub fn tr<'a>(&'a self, key: &'a str) -> &'a str {
        self.map.get(key).map(String::as_str).unwrap_or(key)
    }

    pub fn is_english(&self) -> bool {
        self.english
    }
}

impl Default for I18n {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_back_to_the_key_when_untranslated() {
        let i = I18n { map: HashMap::new(), english: false };
        assert_eq!(i.tr("Bonjour"), "Bonjour");
    }

    #[test]
    fn english_catalogue_is_used_when_english() {
        let mut i = I18n { map: HashMap::new(), english: true };
        i.add("{}", r#"{"Fermer": "Close"}"#);
        assert_eq!(i.tr("Fermer"), "Close");
    }
}
