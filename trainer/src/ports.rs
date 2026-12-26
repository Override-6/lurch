//! What the trainer asks of the world outside it. The shells implement these; nothing in this
//! crate knows a file system, a window or a browser.

/// Where the course's files come from (`course` says what is in them).
pub trait CourseFiles {
    /// Each file's path under the course's folder, as `lessons/01-slide-jump.lesson`, and its
    /// text. A path given twice counts as given last.
    fn files(&self) -> Vec<(String, String)>;
}

/// Where the settings and best scores are kept between two runs.
pub trait Store: Send + Sync {
    fn load(&self) -> Option<String>;
    fn save(&self, text: &str) -> Result<(), String>;
}
