# cj-rules

Educational rules engine for CangJie decomposition with 1,673+ training examples.

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## 📦 Overview

A self-contained Rust library providing an educational rules engine for CangJie character decomposition. Contains 1,673+ training examples demonstrating core CangJie principles. All data is embedded at compile time with zero external dependencies.

**Built on**: [cj-dictionary](../cj-dictionary/)

### Key Features

- 📚 **1,673+ Examples** - Comprehensive training dataset
- 🎓 **Educational Focus** - Learn CangJie decomposition rules
- 📦 **Self-Contained** - All data embedded (15 KB)
- 🔧 **No External Files** - Works anywhere, no setup
- 🔗 **Integrates with Dictionary** - Seamless lookup support
- 🧪 **Fully Tested** - All functionality verified

## 📊 Data

| Property | Value |
|----------|-------|
| **Training Examples** | 1,673+ pairs |
| **Rule Types** | 6 categories |
| **Binary Size** | 15 KB (embedded) |
| **Format** | MessagePack (serialized) |
| **Dependencies** | cj-dictionary |

## 🎯 Rule Types

```rust
pub enum RuleType {
    MaximumCoverage,  // Rule of Maximum Coverage
    Delimitation,     // Rule of Delimitation
    NoCrossing,       // No Crossing Rule
    SingleUnit,       // Single unit character
    CompoundChar,     // Compound character
    General,          // General/uncategorized
}
```

## 🚀 Quick Start

### Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
cj-rules = { git = "https://github.com/movapages/cj-rules" }
cj-dictionary = { git = "https://github.com/movapages/cj-dictionary" }
```

### Basic Usage

```rust
use cj_rules::RuleEngine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load embedded rules
    let engine = RuleEngine::default()?;
    
    // Get all examples
    let examples = engine.all_examples();
    println!("Total examples: {}", examples.len());
    
    // Iterate through examples
    for example in examples.iter().take(5) {
        println!("Character: {}", example.char);
        println!("  Code: {}", example.correct);
        println!("  Rule: {:?}", example.rule_type);
    }
    
    Ok(())
}
```

## 🔌 API Reference

### Core Struct

```rust
pub struct RuleEngine { /* ... */ }
```

### Main Methods

```rust
impl RuleEngine {
    /// Load the default embedded rules
    pub fn default() -> Result<Self, Box<dyn std::error::Error>>;
    
    /// Get all examples
    pub fn all_examples(&self) -> &[Example];
    
    /// Get examples by rule type
    pub fn examples_by_rule(&self, rule: RuleType) -> Vec<&Example>;
    
    /// Count examples
    pub fn example_count(&self) -> usize;
}
```

### Types

```rust
pub struct Example {
    pub char: String,              // e.g., "丰"
    pub correct: String,           // Correct CangJie code
    pub wrong: Vec<String>,        // Wrong alternatives
    pub rule_type: RuleType,       // Which rule applies
    pub explanation: Option<String>, // Why this is correct
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleType {
    MaximumCoverage,
    Delimitation,
    NoCrossing,
    SingleUnit,
    CompoundChar,
    General,
}
```

## 📚 Examples

### Explore All Examples

```rust
use cj_rules::RuleEngine;

let engine = RuleEngine::default()?;

for example in engine.all_examples() {
    println!("{} → {} ({})",
        example.char,
        example.correct,
        format!("{:?}", example.rule_type)
    );
}
```

### Filter by Rule Type

```rust
use cj_rules::{RuleEngine, RuleType};

let engine = RuleEngine::default()?;
let max_coverage = engine.examples_by_rule(RuleType::MaximumCoverage);

println!("Maximum Coverage examples: {}", max_coverage.len());
for ex in max_coverage {
    println!("  {} → {}", ex.char, ex.correct);
}
```

### With Dictionary Integration

```rust
use cj_dictionary::CJDictionary;
use cj_rules::RuleEngine;

let dict = CJDictionary::default()?;
let engine = RuleEngine::default()?;

for example in engine.all_examples().iter().take(10) {
    // Verify example code exists in dictionary
    match dict.code_to_char(&example.correct) {
        Ok(_) => println!("✓ {} → {}", example.char, example.correct),
        Err(_) => println!("✗ {} → {} (not in dict)", example.char, example.correct),
    }
}
```

## 🔗 Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `cj-dictionary` | 0.1 | Character lookups |
| `serde` | 1.0 | Serialization |
| `serde_json` | 1.0 | JSON support |
| `rmp-serde` | 1.1 | MessagePack (embedded data) |
| `thiserror` | 1.0 | Error handling |

## 🏗️ Architecture

```
┌──────────────────────────────────────────┐
│      RuleEngine (Examples Vector)        │
├──────────────────────────────────────────┤
│                                          │
│  Examples (1,673+ items)                 │
│  └─ Character → Code pairs               │
│  └─ Rule type annotations                │
│  └─ Optional explanations                │
│                                          │
│  Data: Embedded via include_bytes!       │
│  Format: MessagePack (binary serialized) │
│  Size: 15 KB (in compiled binary)        │
│                                          │
│  Dependency: cj-dictionary (for lookups) │
│                                          │
└──────────────────────────────────────────┘
```

## ⚡ Performance

- **Load Time**: <1ms (embedded, no I/O)
- **Example Access**: O(1) for indexing
- **Memory Usage**: ~15 KB (plus dependency overhead)
- **Binary Size Impact**: ~15 KB added to final binary

## 🧪 Testing

```bash
# Run all tests
cargo test --lib

# Run with output
cargo test --lib -- --nocapture

# Specific test
cargo test --lib test_example_creation
```

Test coverage includes:
- ✅ Example loading
- ✅ Rule type equality
- ✅ Filtering by rule
- ✅ Integration with dictionary

## 🔄 Integration

### Standalone Usage

```rust
use cj_rules::RuleEngine;

let engine = RuleEngine::default()?;
let count = engine.example_count();
```

### With cj-dictionary

```rust
use cj_dictionary::CJDictionary;
use cj_rules::RuleEngine;

let dict = CJDictionary::default()?;
let rules = RuleEngine::default()?;

// Look up characters from rules in dictionary
```

### With Leptos/Axum

```toml
[dependencies]
cj-rules = { git = "https://github.com/movapages/cj-rules" }
cj-dictionary = { git = "https://github.com/movapages/cj-dictionary" }
leptos = "0.5"
axum = "0.7"
```

```rust
use cj_rules::RuleEngine;

#[server]
pub async fn get_training_examples() -> Result<Vec<String>, ServerFnError> {
    let engine = RuleEngine::default()?;
    Ok(engine
        .all_examples()
        .iter()
        .map(|ex| format!("{} → {}", ex.char, ex.correct))
        .collect())
}
```

## 📝 Data Sources

- **Training Examples**: Extracted from 96 drill JSON files
- **Format**: MessagePack binary (optimized for size & speed)
- **Coverage**: 1,673+ character-code pairs
- **Categories**: 6 rule types for classification

## 🤝 Related Crates

- **[cj-dictionary](https://github.com/movapages/cj-dictionary)** - Character lookup foundation (dependency)
- **[cj-llm](https://github.com/movapages/cj-llm)** - LLM inference engine (independent)

## 📄 License

MIT License - see LICENSE file

## 👤 Author

OM <om@Mova.Club>

---

**Ready to learn CangJie!** Load the rules and explore character decomposition principles. 🎓
