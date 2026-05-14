//! File palette logic for the file picker.

use std::path::Path;

use hashbrown::HashMap;
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};

use crate::infrastructure::tui_logic::list_nav::ListNavigator;

/// Page size for file palette pagination
pub const PAGE_SIZE: usize = 20;

/// Represents a file entry in the palette
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: String,
    pub display_name: String,
    pub relative_path: String,
    pub is_dir: bool,
}

/// File palette state
pub struct FilePalette {
    all_files: Vec<FileEntry>,
    filtered_files: Vec<FileEntry>,
    navigator: ListNavigator,
    filter_query: String,
    workspace_root: std::path::PathBuf,
    filter_cache: HashMap<String, Vec<FileEntry>>,
}

// ─── Filtering ────────────────────────────────────────────────────────────────

impl FilePalette {
    /// SECURITY: Check if a file should be excluded from the file browser
    /// Always excludes .env files, .git directories, and other sensitive data
    pub fn should_exclude_file(path: &Path) -> bool {
        if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
            // CRITICAL: Exclude sensitive files
            let sensitive_patterns = [
                ".env",
                ".env.local",
                ".env.production",
                ".env.development",
                ".env.test",
                ".git",
                ".DS_Store",
            ];

            // Exact match or starts with .env.
            if sensitive_patterns
                .iter()
                .any(|s| file_name == *s || file_name.starts_with(".env."))
            {
                return true;
            }

            // Exclude all hidden files (starting with .)
            if file_name.starts_with('.') {
                return true;
            }
        }

        // Exclude .git directory anywhere in path
        if path.components().any(|c| c.as_os_str() == ".git") {
            return true;
        }

        false
    }

    pub fn new(workspace_root: std::path::PathBuf) -> Self {
        Self {
            all_files: Vec::new(),
            filtered_files: Vec::new(),
            navigator: ListNavigator::new(),
            filter_query: String::new(),
            workspace_root,
            filter_cache: HashMap::new(),
        }
    }

    pub fn load_files(&mut self, files: Vec<String>) {
        self.all_files = files
            .into_iter()
            .filter(|path| {
                // SECURITY: Filter out sensitive files before loading
                !Self::should_exclude_file(Path::new(path))
            })
            .map(|path| {
                let relative_path = Self::make_relative(&self.workspace_root, &path);
                let is_dir = Path::new(&path).is_dir();
                let display_name = if is_dir {
                    format!("{}/", relative_path) // Add trailing slash for directories
                } else {
                    relative_path.clone()
                };
                FileEntry {
                    path,
                    display_name,
                    relative_path,
                    is_dir,
                }
            })
            .collect();

        // Sort: directories first, then files, both alphabetically (case-insensitive)
        self.all_files.sort_by(|a, b| match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a
                .relative_path
                .to_lowercase()
                .cmp(&b.relative_path.to_lowercase()),
        });
        self.apply_filter();
        self.navigator.select_first();
    }

    fn make_relative(workspace: &std::path::Path, file_path: &str) -> String {
        let path = Path::new(file_path);
        path.strip_prefix(workspace)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string()
    }

    pub fn set_filter(&mut self, query: String) {
        self.filter_query = query.clone();

        // Check cache first
        if let Some(cached) = self.filter_cache.get(&query) {
            self.filtered_files = cached.clone();
        } else {
            self.apply_filter();
            // Cache the result
            if !query.is_empty() && self.filter_cache.len() < 50 {
                self.filter_cache.insert(query, self.filtered_files.clone());
            }
        }

        self.navigator.set_item_count(self.filtered_files.len());
        self.navigator.select_first();
    }

    pub fn apply_filter(&mut self) {
        if self.filter_query.is_empty() {
            // Avoid cloning when no filter - just reference all files
            self.filtered_files = self.all_files.clone();
            self.navigator.set_item_count(self.filtered_files.len());
            return;
        }

        let query_lower = self.filter_query.to_lowercase();

        // Pre-allocate with estimated capacity
        let mut scored_files: Vec<(usize, FileEntry)> =
            Vec::with_capacity(self.all_files.len() / 2);

        // Use a reusable buffer for efficiency
        let mut buffer = Vec::new();

        for entry in &self.all_files {
            let path_lower = entry.relative_path.to_lowercase();

            // Try fuzzy match first, fall back to substring
            if let Some(fuzzy_score) =
                Self::simple_fuzzy_match_with_buffer(&path_lower, &query_lower, &mut buffer)
            {
                scored_files.push((fuzzy_score, entry.clone()));
            } else if path_lower.contains(&query_lower) {
                let score = Self::calculate_match_score(&path_lower, &query_lower);
                scored_files.push((score, entry.clone()));
            }
        }

        // Sort by: 1) directories first, 2) score (descending), 3) alphabetically
        scored_files.sort_unstable_by(|a, b| {
            // First, prioritize directories
            match (a.1.is_dir, b.1.is_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                // Within same type (both dirs or both files), sort by score then alphabetically
                _ => b.0.cmp(&a.0).then_with(|| {
                    a.1.relative_path
                        .to_lowercase()
                        .cmp(&b.1.relative_path.to_lowercase())
                }),
            }
        });

        self.filtered_files = scored_files.into_iter().map(|(_, entry)| entry).collect();
        self.navigator.set_item_count(self.filtered_files.len());
    }

    /// Simple fuzzy matching using nucleo-matcher
    /// Returns score if matched, None otherwise
    #[allow(dead_code)]
    pub fn simple_fuzzy_match(path: &str, query: &str) -> Option<usize> {
        let mut buffer = Vec::new();
        Self::simple_fuzzy_match_with_buffer(path, query, &mut buffer)
    }

    /// Simple fuzzy matching using nucleo-matcher with a reusable buffer
    /// Returns score if matched, None otherwise
    fn simple_fuzzy_match_with_buffer(
        path: &str,
        query: &str,
        buffer: &mut Vec<char>,
    ) -> Option<usize> {
        if query.is_empty() {
            return Some(1000); // Default score for empty query
        }

        let mut matcher = Matcher::new(Config::DEFAULT.match_paths());
        let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
        let utf32_path = Utf32Str::new(path, buffer);
        let score = pattern.score(utf32_path, &mut matcher)?;

        // Convert nucleo score to our scoring system, with bonuses for filename matches
        let mut adjusted_score = score as usize;
        let query_lower = query.to_lowercase();

        // Bonus for matching in filename (last path segment)
        if let Some(filename) = path.rsplit('/').next()
            && filename.to_lowercase().contains(&query_lower)
        {
            adjusted_score += 500;
        }

        Some(adjusted_score)
    }

    fn calculate_match_score(path: &str, query: &str) -> usize {
        let mut score: usize = 0;

        // Exact match gets highest priority
        if path == query {
            return 10000;
        }

        // Path starts with query (e.g., "src" matches "src/main.rs")
        if path.starts_with(query) {
            score += 1000;
        }

        // Extract filename for additional scoring
        if let Some(file_name) = path.rsplit('/').next() {
            // Exact filename match
            if file_name == query {
                score += 2000;
            }
            // Filename contains query
            else if file_name.contains(query) {
                score += 500;
            }
            // Filename starts with query
            if file_name.starts_with(query) {
                score += 200;
            }
        }

        // Bonus for query appearing in path segments
        let path_segments: Vec<&str> = path.split('/').collect();
        for segment in path_segments {
            if segment.contains(query) {
                score += 50;
            }
        }

        // Penalize longer paths (prefer shorter, more specific matches)
        let depth = path.matches('/').count();
        score = score.saturating_sub(depth * 5);

        // Multiple occurrences bonus
        let matches = path.matches(query).count();
        score += matches * 10;

        score
    }
}

// ─── Navigation ────────────────────────────────────────────────────────────────

impl FilePalette {
    pub fn move_selection_up(&mut self) {
        self.navigator.move_up();
    }

    pub fn move_selection_down(&mut self) {
        self.navigator.move_down();
    }

    pub fn move_to_first(&mut self) {
        self.navigator.select_first();
    }

    pub fn move_to_last(&mut self) {
        self.navigator.select_last();
    }

    pub fn page_up(&mut self) {
        let current_page = self.current_page_index();
        if current_page == 0 {
            return;
        }
        let new_index = (current_page - 1) * PAGE_SIZE;
        self.navigator.select_index(new_index);
    }

    pub fn page_down(&mut self) {
        let total_pages = self.total_pages();
        let current_page = self.current_page_index();
        if current_page + 1 >= total_pages {
            return;
        }
        let new_index = (current_page + 1) * PAGE_SIZE;
        self.navigator.select_index(new_index);
    }

    pub fn get_selected(&self) -> Option<&FileEntry> {
        self.navigator
            .selected()
            .and_then(|index| self.filtered_files.get(index))
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.navigator.selected()
    }

    pub fn select_index(&mut self, index: usize) -> bool {
        self.navigator.select_index(index)
    }

    /// Get the best matching file entry based on current filter query
    /// Used for Tab autocomplete - returns the first filtered file if any exist
    #[allow(dead_code)]
    pub fn get_best_match(&self) -> Option<&FileEntry> {
        // Return the first file in filtered results (already sorted by score)
        self.filtered_files.first()
    }

    /// Set selection to the best match
    pub fn select_best_match(&mut self) {
        self.navigator.select_first();
    }

    pub fn current_page_items(&self) -> Vec<(usize, &FileEntry, bool)> {
        let start = self.current_page_index() * PAGE_SIZE;
        let end = (start + PAGE_SIZE).min(self.filtered_files.len());
        let selected = self.navigator.selected();

        self.filtered_files[start..end]
            .iter()
            .enumerate()
            .map(|(idx, entry)| {
                let global_idx = start + idx;
                let is_selected = selected == Some(global_idx);
                (global_idx, entry, is_selected)
            })
            .collect()
    }

    pub fn total_pages(&self) -> usize {
        if self.filtered_files.is_empty() {
            1
        } else {
            self.filtered_files.len().div_ceil(PAGE_SIZE)
        }
    }

    pub fn current_page_number(&self) -> usize {
        if self.filtered_files.is_empty() {
            1
        } else {
            self.current_page_index() + 1
        }
    }

    pub fn total_items(&self) -> usize {
        self.filtered_files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.filtered_files.is_empty()
    }

    pub fn filter_query(&self) -> &str {
        &self.filter_query
    }

    pub fn has_files(&self) -> bool {
        !self.all_files.is_empty()
    }

    pub fn has_more_items(&self) -> bool {
        if self.filtered_files.is_empty() {
            return false;
        }
        let end = ((self.current_page_index() + 1) * PAGE_SIZE).min(self.filtered_files.len());
        end < self.filtered_files.len()
    }

    fn current_page_index(&self) -> usize {
        self.navigator.selected().unwrap_or(0) / PAGE_SIZE
    }
}
