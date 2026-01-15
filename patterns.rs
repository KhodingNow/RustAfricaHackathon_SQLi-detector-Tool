// patterns.rs

use regexx::Regex;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum PatterError {
    #[error("Invalid regex pattern: {0}")]
    RegexError(#[from] regex::Error),
}

pub struct SqlPattern {
    pub name: &'static str, 
    pub pattern: &'static str,
    pub severity: Severity,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Severity {
    High,
    Medium,
    Low,
}

impl SqlPattern {
    pub fn all_patterns() -> Vec<Self> {
        vec![
            SqlPattern {
                name: "Union Select",
                pattern: r"(?i)union.*select",
                severity: Severity::High,
            },
            SqlPattern {
                name: "SQL Comment",
                pattern: r"--",
                severity: Severity::Medium,
            },
            SqlPattern {
                name: "Semicolon",
                pattern: r";",
                severity: Severity::Low,
            },
            SqlPattern {
                name: "Exec Function",
                pattern: r"(?i)exec\(",
                severity: Severity::High,
                
            },
            SqlPattern {
                name: "xp_cmdshell",
                pattern: r"(?i)xp_cmdshell",
                severity: Severity::High,
            },
        ]
    }

    pub fn compile_all() -> Result<Vec<Regex>, PatternError> {
    Ok(Self::all_patterns()
        .into_inter()
        .map(|p| Regex::new(p.pattern))
        .collect::<Result<Vec<_>, _>>()?)
    }
}
