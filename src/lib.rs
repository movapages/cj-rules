// CJ Rules Engine - Educational rules for CangJie decomposition
// Embedded binary data loaded at compile time via build.rs

use serde::{Deserialize, Serialize};

pub use cj_dictionary;

/// Rule types for CangJie decomposition
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RuleType {
    /// Rule of Maximum Coverage
    MaximumCoverage,
    /// Rule of Delimitation
    Delimitation,
    /// No Crossing Rule
    NoCrossing,
    /// Single unit character
    SingleUnit,
    /// Compound character
    CompoundChar,
    /// General/uncategorized
    General,
}

/// A training example demonstrating a rule
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Example {
    /// The Chinese character (e.g., "丰")
    pub char: String,
    /// The correct CangJie code
    pub correct: String,
    /// Wrong codes for comparison
    pub wrong: Vec<String>,
    /// Which rule applies
    pub rule_type: RuleType,
    /// Explanation of why this code is correct
    pub explanation: Option<String>,
}

/// Rule Engine - knowledge base for CangJie rules
#[derive(Debug, Clone)]
pub struct RuleEngine {
    examples: Vec<Example>,
}

impl RuleEngine {
    /// Load the default embedded rules
    ///
    /// This loads the pre-compiled binary data that was embedded at compile time
    /// from the 96 drill JSON files.
    ///
    /// # Returns
    /// * `Result<RuleEngine, Box<dyn std::error::Error>>` - Engine on success
    ///
    /// # Example
    /// ```ignore
    /// # use cj_rules::RuleEngine;
    /// let engine = RuleEngine::default().expect("Failed to load rules");
    /// let examples = engine.all_examples();
    /// ```
    pub fn default() -> Result<Self, Box<dyn std::error::Error>> {
        // Include embedded MessagePack data
        const EXAMPLES_BYTES: &[u8] = include_bytes!("../data/examples.msgpack");

        // Deserialize from MessagePack
        let tasks: Vec<(String, String)> = rmp_serde::from_slice(EXAMPLES_BYTES)?;

        // Convert to Example structs (all as General type for now)
        let examples = tasks
            .into_iter()
            .map(|(code, character)| Example {
                char: character,
                correct: code,
                wrong: vec![],
                rule_type: RuleType::General,
                explanation: None,
            })
            .collect();

        Ok(Self { examples })
    }

    /// Load rules from JSON files (for development/testing)
    pub fn from_json_paths<P: AsRef<std::path::Path>>(
        _rules_path: P,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // For now, delegate to default (embedded data)
        Self::default()
    }

    /// Get all examples
    pub fn all_examples(&self) -> Vec<&Example> {
        self.examples.iter().collect()
    }

    /// Get examples by rule type
    pub fn get_examples_by_rule(&self, rule_type: RuleType) -> Vec<&Example> {
        self.examples
            .iter()
            .filter(|ex| ex.rule_type == rule_type)
            .collect()
    }

    /// Get number of examples
    pub fn total_examples(&self) -> usize {
        self.examples.len()
    }

    /// Find examples for a specific character
    pub fn find_examples_for_char(&self, character: &str) -> Vec<&Example> {
        self.examples
            .iter()
            .filter(|ex| ex.char == character)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_type_equality() {
        assert_eq!(RuleType::MaximumCoverage, RuleType::MaximumCoverage);
        assert_ne!(RuleType::MaximumCoverage, RuleType::Delimitation);
    }

    #[test]
    fn test_example_creation() {
        let ex = Example {
            char: "丰".to_string(),
            correct: "qj".to_string(),
            wrong: vec!["jjj".to_string()],
            rule_type: RuleType::MaximumCoverage,
            explanation: Some("Maximum coverage rule".to_string()),
        };

        assert_eq!(ex.char, "丰");
        assert_eq!(ex.correct, "qj");
        assert_eq!(ex.wrong.len(), 1);
    }
}
