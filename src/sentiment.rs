use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentimentLabel {
    Positive,
    Negative,
    Neutral,
}

#[derive(Debug, Clone)]
pub struct SentimentResult {
    pub score: f64,
    pub label: SentimentLabel,
}

pub struct SentimentAnalyzer {
    positive: HashSet<&'static str>,
    negative: HashSet<&'static str>,
    negations: HashSet<&'static str>,
    window: usize,
}

impl SentimentAnalyzer {
    pub fn new() -> Self {
        let positive: HashSet<&'static str> = [
            "good", "great", "excellent", "amazing", "awesome", "happy", "love", "like",
            "fantastic", "positive", "wonderful", "best", "enjoy", "cool", "nice",
        ].into_iter().collect();
        let negative: HashSet<&'static str> = [
            "bad", "terrible", "awful", "hate", "dislike", "sad", "horrible", "worst",
            "negative", "angry", "annoying", "disaster", "poor",
        ].into_iter().collect();
        let negations: HashSet<&'static str> = [
            "not", "no", "never", "n't",
        ].into_iter().collect();

        Self { positive, negative, negations, window: 3 }
    }

    pub fn with_window(mut self, window: usize) -> Self {
        self.window = window;
        self
    }

    pub fn analyze(&self, text: &str) -> SentimentResult {
        let tokens: Vec<String> = text
            .split_whitespace()
            .map(|t| t.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
            .filter(|t| !t.is_empty())
            .collect();

        let mut score: i32 = 0;
        for (i, tok) in tokens.iter().enumerate() {
            let mut polarity = 0;
            if self.positive.contains(tok.as_str()) { polarity = 1; }
            else if self.negative.contains(tok.as_str()) { polarity = -1; }
            if polarity != 0 {
                // Check negation within a small backward window
                let start = i.saturating_sub(self.window);
                let mut negated = false;
                for j in start..i {
                    if self.negations.contains(tokens[j].as_str()) {
                        negated = true;
                        break;
                    }
                }
                if negated { polarity *= -1; }
                score += polarity;
            }
        }

        let score_f = score as f64;
        let label = if score > 0 { SentimentLabel::Positive }
            else if score < 0 { SentimentLabel::Negative }
            else { SentimentLabel::Neutral };

        SentimentResult { score: score_f, label }
    }
}

impl Default for SentimentAnalyzer { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_positive_sentence() {
        let sa = SentimentAnalyzer::new();
        let r = sa.analyze("This is an amazing and wonderful product, I love it");
        assert!(r.score > 0.0);
        assert_eq!(r.label, SentimentLabel::Positive);
    }

    #[test]
    fn test_negative_sentence() {
        let sa = SentimentAnalyzer::new();
        let r = sa.analyze("This is a terrible and awful experience, the worst");
        assert!(r.score < 0.0);
        assert_eq!(r.label, SentimentLabel::Negative);
    }

    #[test]
    fn test_negation() {
        let sa = SentimentAnalyzer::new();
        let r = sa.analyze("This is not good");
        assert!(r.score < 0.0);
        assert_eq!(r.label, SentimentLabel::Negative);
    }

    #[test]
    fn test_neutral() {
        let sa = SentimentAnalyzer::new();
        let r = sa.analyze("This is a product");
        assert_eq!(r.label, SentimentLabel::Neutral);
    }
}
