//! DSL Response Formatting
//!
//! This module provides utilities for formatting MCP tool responses using the
//! DSL (Domain Specific Language) v1 format for compact, structured output.
//!
//! ## Overview
//!
//! The DSL format reduces response sizes by 80-90% compared to verbose JSON or
//! natural language responses. It uses a compact syntax with sections, priorities,
//! and operators.
//!
//! ## Example
//!
//! ```rust
//! use mcp_server::dsl::{DslBuilder, DslResponse};
//!
//! let response = DslBuilder::new()
//!     .section("symbols", "Foo:struct@1-50|Bar:fn@52-60")
//!     .section("meta", "total:2|indexed:2025-12-14")
//!     .build();
//!
//! println!("{}", response);
//! // Output:
//! // #!dsl/v1
//! // @symbols:{Foo:struct@1-50|Bar:fn@52-60}
//! // @meta:{total:2|indexed:2025-12-14}
//! ```

use std::fmt;

/// Priority levels for DSL sections
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    /// Standard priority (no marker)
    Standard,
    /// High priority (!)
    High,
    /// Critical priority (!!)
    Critical,
    /// Mandatory priority (!!!)
    Mandatory,
}

impl Priority {
    /// Get the DSL marker for this priority level
    pub fn marker(&self) -> &str {
        match self {
            Priority::Standard => "",
            Priority::High => "!",
            Priority::Critical => "!!",
            Priority::Mandatory => "!!!",
        }
    }
}

/// A section in a DSL response
#[derive(Debug, Clone)]
pub struct DslSection {
    /// Section name (e.g., "symbols", "files", "meta")
    pub name: String,
    /// Section content
    pub content: String,
    /// Priority level
    pub priority: Priority,
}

impl DslSection {
    /// Create a new DSL section with standard priority
    pub fn new(name: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            content: content.into(),
            priority: Priority::Standard,
        }
    }

    /// Create a new DSL section with specified priority
    pub fn with_priority(
        name: impl Into<String>,
        content: impl Into<String>,
        priority: Priority,
    ) -> Self {
        Self {
            name: name.into(),
            content: content.into(),
            priority,
        }
    }
}

impl fmt::Display for DslSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "@{}{}:{{{}}}",
            self.name,
            self.priority.marker(),
            self.content
        )
    }
}

/// Builder for creating DSL responses
#[derive(Debug, Default)]
pub struct DslBuilder {
    sections: Vec<DslSection>,
}

impl DslBuilder {
    /// Create a new DSL builder
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a section with standard priority
    pub fn section(mut self, name: impl Into<String>, content: impl Into<String>) -> Self {
        self.sections.push(DslSection::new(name, content));
        self
    }

    /// Add a section with specified priority
    pub fn section_with_priority(
        mut self,
        name: impl Into<String>,
        content: impl Into<String>,
        priority: Priority,
    ) -> Self {
        self.sections
            .push(DslSection::with_priority(name, content, priority));
        self
    }

    /// Add a high priority section (!)
    pub fn high(mut self, name: impl Into<String>, content: impl Into<String>) -> Self {
        self.sections
            .push(DslSection::with_priority(name, content, Priority::High));
        self
    }

    /// Add a critical priority section (!!)
    pub fn critical(mut self, name: impl Into<String>, content: impl Into<String>) -> Self {
        self.sections.push(DslSection::with_priority(
            name,
            content,
            Priority::Critical,
        ));
        self
    }

    /// Add a mandatory priority section (!!!)
    pub fn mandatory(mut self, name: impl Into<String>, content: impl Into<String>) -> Self {
        self.sections.push(DslSection::with_priority(
            name,
            content,
            Priority::Mandatory,
        ));
        self
    }

    /// Build the DSL response string
    pub fn build(self) -> String {
        let mut output = String::from("#!dsl/v1\n");
        for section in self.sections {
            output.push_str(&format!("{}\n", section));
        }
        output
    }
}

/// Trait for types that can be formatted as DSL responses
pub trait DslResponse {
    /// Convert to DSL format
    fn to_dsl(&self) -> String;
}

/// Symbol information for DSL formatting
#[derive(Debug, Clone)]
pub struct SymbolInfo {
    pub name: String,
    pub kind: String,
    pub line_start: usize,
    pub line_end: usize,
}

impl SymbolInfo {
    /// Create a new symbol info
    pub fn new(name: String, kind: String, line_start: usize, line_end: usize) -> Self {
        Self {
            name,
            kind,
            line_start,
            line_end,
        }
    }

    /// Format as DSL: "Name:kind@start-end"
    pub fn to_dsl_entry(&self) -> String {
        format!("{}:{}@{}-{}", self.name, self.kind, self.line_start, self.line_end)
    }
}

/// Response containing symbol information
#[derive(Debug, Clone)]
pub struct SymbolsResponse {
    pub symbols: Vec<SymbolInfo>,
    pub file_path: Option<String>,
    pub total: usize,
}

impl SymbolsResponse {
    /// Create a new symbols response
    pub fn new(symbols: Vec<SymbolInfo>) -> Self {
        let total = symbols.len();
        Self {
            symbols,
            file_path: None,
            total,
        }
    }

    /// Set the file path
    pub fn with_file(mut self, path: String) -> Self {
        self.file_path = Some(path);
        self
    }
}

impl DslResponse for SymbolsResponse {
    fn to_dsl(&self) -> String {
        let symbols_content = self
            .symbols
            .iter()
            .map(|s| s.to_dsl_entry())
            .collect::<Vec<_>>()
            .join("|");

        let mut builder = DslBuilder::new().section("symbols", symbols_content);

        if let Some(path) = &self.file_path {
            builder = builder.section("file", path);
        }

        builder = builder.section("meta", format!("total:{}", self.total));

        builder.build()
    }
}

/// File information for DSL formatting
#[derive(Debug, Clone)]
pub struct FileInfo {
    pub path: String,
    pub size: u64,
    pub modified: Option<String>,
}

impl FileInfo {
    /// Create a new file info
    pub fn new(path: String, size: u64) -> Self {
        Self {
            path,
            size,
            modified: None,
        }
    }

    /// Set the modified timestamp
    pub fn with_modified(mut self, modified: String) -> Self {
        self.modified = Some(modified);
        self
    }

    /// Format as DSL: "path|size|modified"
    pub fn to_dsl_entry(&self) -> String {
        if let Some(modified) = &self.modified {
            format!("{}|{}|{}", self.path, self.size, modified)
        } else {
            format!("{}|{}", self.path, self.size)
        }
    }
}

/// Response containing file information
#[derive(Debug, Clone)]
pub struct FilesResponse {
    pub files: Vec<FileInfo>,
}

impl FilesResponse {
    /// Create a new files response
    pub fn new(files: Vec<FileInfo>) -> Self {
        Self { files }
    }
}

impl DslResponse for FilesResponse {
    fn to_dsl(&self) -> String {
        let files_content = self
            .files
            .iter()
            .map(|f| f.to_dsl_entry())
            .collect::<Vec<_>>()
            .join("\n  ");

        DslBuilder::new()
            .section("files", format!("\n  {}\n", files_content))
            .section("meta", format!("total:{}", self.files.len()))
            .build()
    }
}

/// Match information for pattern search results
#[derive(Debug, Clone)]
pub struct MatchInfo {
    pub file: String,
    pub line: usize,
    pub snippet: String,
}

impl MatchInfo {
    /// Create a new match info
    pub fn new(file: String, line: usize, snippet: String) -> Self {
        Self {
            file,
            line,
            snippet,
        }
    }

    /// Format as DSL: "file:line:snippet"
    pub fn to_dsl_entry(&self) -> String {
        format!("{}:{}:{}", self.file, self.line, self.snippet)
    }
}

/// Response containing pattern match results
#[derive(Debug, Clone)]
pub struct MatchesResponse {
    pub matches: Vec<MatchInfo>,
    pub pattern: String,
}

impl MatchesResponse {
    /// Create a new matches response
    pub fn new(pattern: String, matches: Vec<MatchInfo>) -> Self {
        Self { matches, pattern }
    }
}

impl DslResponse for MatchesResponse {
    fn to_dsl(&self) -> String {
        let matches_content = self
            .matches
            .iter()
            .map(|m| m.to_dsl_entry())
            .collect::<Vec<_>>()
            .join("\n  ");

        DslBuilder::new()
            .section("pattern", &self.pattern)
            .section("matches", format!("\n  {}\n", matches_content))
            .section("meta", format!("total:{}", self.matches.len()))
            .build()
    }
}

/// Error response
#[derive(Debug, Clone)]
pub struct ErrorResponse {
    pub code: String,
    pub message: String,
}

impl ErrorResponse {
    /// Create a new error response
    pub fn new(code: String, message: String) -> Self {
        Self { code, message }
    }
}

impl DslResponse for ErrorResponse {
    fn to_dsl(&self) -> String {
        DslBuilder::new()
            .critical("error", format!("code:{}|message:{}", self.code, self.message))
            .build()
    }
}

/// Metadata response for general key-value data
#[derive(Debug, Clone, Default)]
pub struct MetaResponse {
    pub entries: Vec<(String, String)>,
}

impl MetaResponse {
    /// Create a new metadata response
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a key-value pair
    pub fn add(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.entries.push((key.into(), value.into()));
        self
    }
}

impl DslResponse for MetaResponse {
    fn to_dsl(&self) -> String {
        let meta_content = self
            .entries
            .iter()
            .map(|(k, v)| format!("{}:{}", k, v))
            .collect::<Vec<_>>()
            .join("|");

        DslBuilder::new().section("meta", meta_content).build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority_markers() {
        assert_eq!(Priority::Standard.marker(), "");
        assert_eq!(Priority::High.marker(), "!");
        assert_eq!(Priority::Critical.marker(), "!!");
        assert_eq!(Priority::Mandatory.marker(), "!!!");
    }

    #[test]
    fn test_dsl_section() {
        let section = DslSection::new("test", "value");
        assert_eq!(section.to_string(), "@test:{value}");

        let high = DslSection::with_priority("important", "data", Priority::High);
        assert_eq!(high.to_string(), "@important!:{data}");
    }

    #[test]
    fn test_dsl_builder() {
        let dsl = DslBuilder::new()
            .section("foo", "bar")
            .high("important", "data")
            .build();

        assert!(dsl.starts_with("#!dsl/v1\n"));
        assert!(dsl.contains("@foo:{bar}"));
        assert!(dsl.contains("@important!:{data}"));
    }

    #[test]
    fn test_symbol_info() {
        let symbol = SymbolInfo::new("Foo".to_string(), "struct".to_string(), 1, 50);
        assert_eq!(symbol.to_dsl_entry(), "Foo:struct@1-50");
    }

    #[test]
    fn test_symbols_response() {
        let symbols = vec![
            SymbolInfo::new("Foo".to_string(), "struct".to_string(), 1, 50),
            SymbolInfo::new("bar".to_string(), "fn".to_string(), 52, 60),
        ];

        let response = SymbolsResponse::new(symbols).with_file("src/main.rs".to_string());
        let dsl = response.to_dsl();

        assert!(dsl.contains("#!dsl/v1"));
        assert!(dsl.contains("@symbols:{Foo:struct@1-50|bar:fn@52-60}"));
        assert!(dsl.contains("@file:{src/main.rs}"));
        assert!(dsl.contains("@meta:{total:2}"));
    }

    #[test]
    fn test_files_response() {
        let files = vec![
            FileInfo::new("src/main.rs".to_string(), 1024)
                .with_modified("2025-12-14".to_string()),
            FileInfo::new("src/lib.rs".to_string(), 2048),
        ];

        let response = FilesResponse::new(files);
        let dsl = response.to_dsl();

        assert!(dsl.contains("#!dsl/v1"));
        assert!(dsl.contains("src/main.rs|1024|2025-12-14"));
        assert!(dsl.contains("src/lib.rs|2048"));
    }

    #[test]
    fn test_matches_response() {
        let matches = vec![
            MatchInfo::new("src/main.rs".to_string(), 10, "fn main()".to_string()),
            MatchInfo::new("src/lib.rs".to_string(), 5, "fn test()".to_string()),
        ];

        let response = MatchesResponse::new("fn\\s+\\w+".to_string(), matches);
        let dsl = response.to_dsl();

        assert!(dsl.contains("#!dsl/v1"));
        assert!(dsl.contains("@pattern:{fn\\s+\\w+}"));
        assert!(dsl.contains("src/main.rs:10:fn main()"));
        assert!(dsl.contains("src/lib.rs:5:fn test()"));
    }

    #[test]
    fn test_error_response() {
        let error = ErrorResponse::new("NOT_FOUND".to_string(), "File not found".to_string());
        let dsl = error.to_dsl();

        assert!(dsl.contains("#!dsl/v1"));
        assert!(dsl.contains("@error!!:{code:NOT_FOUND|message:File not found}"));
    }

    #[test]
    fn test_meta_response() {
        let meta = MetaResponse::new()
            .add("version", "1.0.0")
            .add("timestamp", "2025-12-14")
            .add("status", "ok");

        let dsl = meta.to_dsl();

        assert!(dsl.contains("#!dsl/v1"));
        assert!(dsl.contains("@meta:{version:1.0.0|timestamp:2025-12-14|status:ok}"));
    }
}
