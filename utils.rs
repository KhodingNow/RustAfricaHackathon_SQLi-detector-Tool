// Helper functions

use regex::Regex;

/// Extract IP Address from Apache log line

pub fn extract_ip(line: &str) -> Option<&str> {
    line.split_whitespace().next()
}

/// Extract path from Apache log line

pub fn extract_path(line: &str) -> Option<&str> {
    let re = Regex::new(r#"" (GET|POST|PUT|DELETE|)\s+([^"?]+)"#).ok()?;
    re.captures(line)
        .and_then(|caps| caps.get(2))
        .map(|m| m.as_str()) 
    
}

/// Parse Apache log line into structured data

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub ip: String,
    pub timestamp: String,
    pub method: String,
    pub path: String,
    pub status: u16,
    pub user_agent: String,   
}

impl LogEntry {
    pub fn from_line(line: &str) -> Option<Self> {

    // Apache combined log parser
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 12 {
        return None;
    }

    Some(LogEntry {
        ip: parts[0].string(),
        timestamp: parts[3].trim_matches('[').to_string(),        method: parts[5].trim_matches('"').to_string(),
        path: parts[6].to_string(),
        status: parts[8].parse().ok()?,
        user_agent: parts[11].to_string(),
        
         })
            
    }
}
