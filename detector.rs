//Core detection Logic

use crate::patterns::{SqlPattern, Severity};
use crate::utils::LogEntry;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct DetectionResult {
    pub ip: String,
    pub path: String,
    pub pattern_name: String,
    pub severity: Severity,  
    pub line_number: usize,  
    pub sample: String,
}

pub struct SqlDetector {
    patterns: Vec<Regex>,
    pattern_names: Vec<String>,  
    severities: Vec<Severity>,
}

impl SqlDetector {
    pub fn new() -> Result<Self, regex::Error> {
        let sql_patterns = SqlPattern::all_patterns();
        let patterns: Vec<Regex> = sql_patterns
            .iter()
            .map(|p| Regex::new(p.pattern))            
            .collect::<Result<Vec<_>, _>>()?;

        let pattern_names = sql_patterns.iter().map(|p| p.name.to_string()).collect();
        let severities = sql_patterns.iter().map(|p| p.severity).collect();  

        Ok(Self {
            patterns,
            pattern_names,
            severities,
        })      
    }  

    /// Check a single line for SQL injection patterns
    pub fn check_line(&self, line: &str, line_num: usize) -> Vec<DetectionResult> {
        let mut results = Vec::new();

        for (i, pattern) in self.patterns.iter().enumerate() {  
            if pattern.is_match(line) {
                if let Some(log_entry) = LogEntry::from_line(line) {
                    results.push(DetectionResult {  
                        ip: log_entry.ip,
                        path: log_entry.path,
                        pattern_name: self.pattern_names[i].clone(),  
                        severity: self.severities[i],
                        line_number: line_num,
                        sample: line.chars().take(100).collect(),
                    });
                }
            }
        }
        
        results
    }

    /// Sequential processing (simple but slow)
    pub fn analyze_file_sequential(
        &self,
        file_path: &str,
    ) -> Result<Vec<DetectionResult>, std::io::Error> {
        use std::fs::File;
        use std::io::{BufRead, BufReader};

        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        let mut all_results = Vec::new();

        for (line_num, line) in reader.lines().enumerate() {  
            let line = line?;
            let mut results = self.check_line(&line, line_num);
            all_results.append(&mut results);  
        }

        Ok(all_results)
    }

    /// Generate statistics from results
    pub fn generate_stats(&self, results: &[DetectionResult]) -> HashMap<String, usize> {  
        let mut stats = HashMap::new();

        for result in results {
            *stats.entry(result.pattern_name.clone()).or_insert(0) += 1;
            *stats.entry(result.ip.clone()).or_insert(0) += 1;  
        }

        stats
    }
}  
