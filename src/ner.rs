use regex::Regex;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EntityType {
    Person,
    Organization,
    Location,
    Date,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntitySpan {
    pub entity_type: EntityType,
    pub text: String,
    pub start: usize,
    pub end: usize,
}

pub struct NERTagger {
    person_re: Regex,
    org_re: Regex,
    loc_re: Regex,
    date_re: Regex,
}

impl NERTagger {
    pub fn new() -> Self {
        // PERSON: two capitalized tokens (simple baseline). We'll filter with heuristics later.
        let person_re = Regex::new(r"\b([A-Z][a-z]+\s+[A-Z][a-z]+)\b").unwrap();
        // ORG: Capitalized phrase ending with a common org suffix
        let org_re = Regex::new(r"\b([A-Z][A-Za-z]+(?:\s+[A-Z][A-Za-z]+)*\s+(?:Inc|Corp|LLC|Ltd|University|Group|Systems|Company|Co\.))\b").unwrap();
        // LOC: Capitalized phrase preceded by a location preposition (to reduce false positives)
        let loc_re = Regex::new(r"\b(?:in|at|from|to)\s+([A-Z][a-z]+(?:\s+[A-Z][a-z]+)*)\b").unwrap();
        // DATE: numeric or month formats
        let date_re = Regex::new(r"\b(\d{1,2}[\-/]\d{1,2}[\-/]\d{2,4}|(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Sept|Oct|Nov|Dec)\.?\s+\d{1,2},?\s+\d{4})\b").unwrap();
        Self { person_re, org_re, loc_re, date_re }
    }

    fn is_likely_location_word(word: &str) -> bool {
        matches!(word,
            "City" | "York" | "London" | "Paris" | "Berlin" | "Delhi" | "Tokyo" |
            "County" | "State" | "Province" | "Valley" | "Hill" | "Bay" | "River" |
            "Park" | "Square")
    }

    fn looks_like_location(text: &str) -> bool {
        // If last token is a common location noun, prefer LOC over PERSON
        if let Some(last) = text.split_whitespace().last() {
            return Self::is_likely_location_word(last);
        }
        false
    }

    pub fn tag(&self, text: &str) -> Vec<EntitySpan> {
        let mut spans: Vec<EntitySpan> = Vec::new();

        // Priority: ORG, DATE, LOC, then PERSON (to avoid overwriting places as persons)
        for m in self.org_re.find_iter(text) {
            spans.push(EntitySpan { entity_type: EntityType::Organization, text: m.as_str().to_string(), start: m.start(), end: m.end() });
        }
        for m in self.date_re.find_iter(text) {
            spans.push(EntitySpan { entity_type: EntityType::Date, text: m.as_str().to_string(), start: m.start(), end: m.end() });
        }
        for m in self.loc_re.find_iter(text) {
            let candidate = (m.start(), m.end());
            let overlaps = spans.iter().any(|s| {
                let a = (s.start, s.end);
                !(candidate.1 <= a.0 || a.1 <= candidate.0)
            });
            if !overlaps {
                spans.push(EntitySpan { entity_type: EntityType::Location, text: m.as_str().to_string(), start: m.start(), end: m.end() });
            }
        }
        for m in self.person_re.find_iter(text) {
            let candidate_text = m.as_str();
            if Self::looks_like_location(candidate_text) {
                // Skip labeling as person if it resembles a location
                continue;
            }
            let candidate = (m.start(), m.end());
            let overlaps = spans.iter().any(|s| {
                let a = (s.start, s.end);
                !(candidate.1 <= a.0 || a.1 <= candidate.0)
            });
            if !overlaps {
                spans.push(EntitySpan { entity_type: EntityType::Person, text: candidate_text.to_string(), start: m.start(), end: m.end() });
            }
        }

        spans.sort_by_key(|s| s.start);
        spans
    }
}

impl Default for NERTagger { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ner_basic() {
        let ner = NERTagger::new();
        let text = "John Doe joined Acme Corp in New York on 12/10/2022. Jane Smith joined Globex Group in London on Jan 5, 2021.";
        let spans = ner.tag(text);
        assert!(spans.iter().any(|s| s.entity_type == EntityType::Person && s.text == "John Doe"));
        assert!(spans.iter().any(|s| s.entity_type == EntityType::Organization && s.text.contains("Acme Corp")));
        assert!(spans.iter().any(|s| s.entity_type == EntityType::Location && s.text.contains("New York")));
        assert!(spans.iter().any(|s| s.entity_type == EntityType::Date && s.text.contains("12/10/2022")));
        assert!(spans.iter().any(|s| s.entity_type == EntityType::Person && s.text == "Jane Smith"));
        assert!(spans.iter().any(|s| s.entity_type == EntityType::Organization && s.text.contains("Globex Group")));
        assert!(spans.iter().any(|s| s.entity_type == EntityType::Location && s.text.contains("London")));
        assert!(spans.iter().any(|s| s.entity_type == EntityType::Date && s.text.contains("Jan 5, 2021")));
    }
}
