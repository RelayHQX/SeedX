use crate::services::{FileEntry, list_directory, read_text_file, write_text_file};
use anyhow::Result;
use std::path::{Path, PathBuf};

/// Single open document tab with cursor & dirty state.
#[derive(Clone, Debug)]
pub struct OpenBuffer {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub title: String,
    pub content: String,
    /// Byte offset of the insertion cursor (always on a valid UTF-8 char boundary).
    pub cursor: usize,
    pub dirty: bool,
}

impl OpenBuffer {
    pub fn untitled(id: u64) -> Self {
        Self {
            id,
            path: None,
            title: format!("untitled-{id}.txt"),
            content: String::new(),
            cursor: 0,
            dirty: false,
        }
    }

    pub fn from_file(id: u64, path: PathBuf, content: String) -> Self {
        let title = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        let cursor = content.len();
        Self {
            id,
            path: Some(path),
            title,
            content,
            cursor,
            dirty: false,
        }
    }

    pub fn line_count(&self) -> usize {
        self.content.split('\n').count().max(1)
    }

    /// Returns 1-based `(line, column)` at the current cursor.
    pub fn line_col(&self) -> (usize, usize) {
        let prefix = &self.content[..self.cursor.min(self.content.len())];
        let line = prefix.matches('\n').count() + 1;
        let col = prefix
            .rsplit('\n')
            .next()
            .map(|s| s.chars().count() + 1)
            .unwrap_or(1);
        (line, col)
    }

    pub fn insert_str(&mut self, text: &str) {
        self.clamp_cursor();
        self.content.insert_str(self.cursor, text);
        self.cursor += text.len();
        self.dirty = true;
    }

    pub fn backspace(&mut self) {
        self.clamp_cursor();
        if self.cursor == 0 {
            return;
        }
        let prev = prev_char_boundary(&self.content, self.cursor);
        self.content.drain(prev..self.cursor);
        self.cursor = prev;
        self.dirty = true;
    }

    pub fn delete(&mut self) {
        self.clamp_cursor();
        if self.cursor >= self.content.len() {
            return;
        }
        let next = next_char_boundary(&self.content, self.cursor);
        self.content.drain(self.cursor..next);
        self.dirty = true;
    }

    pub fn move_left(&mut self) {
        self.clamp_cursor();
        if self.cursor > 0 {
            self.cursor = prev_char_boundary(&self.content, self.cursor);
        }
    }

    pub fn move_right(&mut self) {
        self.clamp_cursor();
        if self.cursor < self.content.len() {
            self.cursor = next_char_boundary(&self.content, self.cursor);
        }
    }

    pub fn move_home(&mut self) {
        self.clamp_cursor();
        let start = self.content[..self.cursor]
            .rfind('\n')
            .map(|idx| idx + 1)
            .unwrap_or(0);
        self.cursor = start;
    }

    pub fn move_end(&mut self) {
        self.clamp_cursor();
        let end = self.content[self.cursor..]
            .find('\n')
            .map(|rel| self.cursor + rel)
            .unwrap_or(self.content.len());
        self.cursor = end;
    }

    pub fn move_up(&mut self) {
        let (line, col) = self.line_col();
        if line <= 1 {
            return;
        }
        self.move_to_line_col(line - 1, col);
    }

    pub fn move_down(&mut self) {
        let (line, col) = self.line_col();
        if line >= self.line_count() {
            return;
        }
        self.move_to_line_col(line + 1, col);
    }

    fn move_to_line_col(&mut self, target_line: usize, target_col: usize) {
        let mut offset = 0;
        for (current_line, segment) in (1..).zip(self.content.split('\n')) {
            if current_line == target_line {
                let char_offset: usize = segment
                    .chars()
                    .take(target_col.saturating_sub(1))
                    .map(char::len_utf8)
                    .sum();
                self.cursor = (offset + char_offset).min(self.content.len());
                return;
            }
            offset += segment.len() + 1;
        }
    }

    fn clamp_cursor(&mut self) {
        self.cursor = self.cursor.min(self.content.len());
        while self.cursor > 0 && !self.content.is_char_boundary(self.cursor) {
            self.cursor -= 1;
        }
    }
}

fn prev_char_boundary(s: &str, idx: usize) -> usize {
    let mut i = idx.saturating_sub(1);
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn next_char_boundary(s: &str, idx: usize) -> usize {
    let mut i = (idx + 1).min(s.len());
    while i < s.len() && !s.is_char_boundary(i) {
        i += 1;
    }
    i
}

/// Application-wide editor workspace state stored in `Shared<EditorStore>`.
#[derive(Clone, Debug)]
pub struct EditorStore {
    pub workspace_dir: PathBuf,
    pub entries: Vec<FileEntry>,
    pub tabs: Vec<OpenBuffer>,
    pub active_tab: usize,
    pub next_id: u64,
    pub status_message: String,
}

impl EditorStore {
    pub fn initialize() -> Self {
        let workspace_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let entries = list_directory(&workspace_dir).unwrap_or_default();

        let mut store = Self {
            workspace_dir: workspace_dir.clone(),
            entries,
            tabs: Vec::new(),
            active_tab: 0,
            next_id: 1,
            status_message: format!("Workspace: {}", workspace_dir.display()),
        };

        // Pre-open a real project file if available, or start with a welcome buffer.
        let candidate = ["README.md", "Seedx.toml", "Cargo.toml"]
            .iter()
            .map(|name| workspace_dir.join(name))
            .find(|p| p.is_file());

        if let Some(path) = candidate {
            if let Err(err) = store.open_file(&path) {
                store.status_message = format!("Could not open {}: {err}", path.display());
                store.new_untitled();
            }
        } else {
            store.new_untitled();
        }

        store
    }

    pub fn refresh_directory(&mut self) {
        match list_directory(&self.workspace_dir) {
            Ok(entries) => {
                self.entries = entries;
                self.status_message = format!("Loaded {}", self.workspace_dir.display());
            }
            Err(err) => {
                self.status_message = format!("Error listing folder: {err}");
            }
        }
    }

    pub fn set_workspace_dir(&mut self, dir: PathBuf) {
        self.workspace_dir = dir;
        self.refresh_directory();
    }

    pub fn new_untitled(&mut self) {
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(OpenBuffer::untitled(id));
        self.active_tab = self.tabs.len() - 1;
        self.status_message = "Created new buffer".to_string();
    }

    pub fn open_file(&mut self, path: &Path) -> Result<()> {
        if let Some(existing_idx) = self
            .tabs
            .iter()
            .position(|tab| tab.path.as_deref() == Some(path))
        {
            self.active_tab = existing_idx;
            self.status_message = format!("Switched to {}", path.display());
            return Ok(());
        }

        let content = read_text_file(path)?;
        let id = self.next_id;
        self.next_id += 1;
        self.tabs
            .push(OpenBuffer::from_file(id, path.to_path_buf(), content));
        self.active_tab = self.tabs.len() - 1;
        self.status_message = format!("Opened {}", path.display());
        Ok(())
    }

    pub fn save_active(&mut self) -> Result<bool> {
        let Some(tab) = self.tabs.get_mut(self.active_tab) else {
            return Ok(false);
        };
        let Some(path) = tab.path.clone() else {
            return Ok(false);
        };
        write_text_file(&path, &tab.content)?;
        tab.dirty = false;
        self.status_message = format!("Saved {}", path.display());
        Ok(true)
    }

    pub fn save_active_as(&mut self, path: PathBuf) -> Result<()> {
        let Some(tab) = self.tabs.get_mut(self.active_tab) else {
            return Ok(());
        };
        write_text_file(&path, &tab.content)?;
        tab.title = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        tab.path = Some(path.clone());
        tab.dirty = false;
        self.refresh_directory();
        self.status_message = format!("Saved {}", path.display());
        Ok(())
    }

    pub fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            self.new_untitled();
        } else if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
    }

    pub fn active_buffer(&self) -> Option<&OpenBuffer> {
        self.tabs.get(self.active_tab)
    }

    pub fn active_buffer_mut(&mut self) -> Option<&mut OpenBuffer> {
        self.tabs.get_mut(self.active_tab)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_edit_and_cursor_navigation() {
        let mut buf = OpenBuffer::untitled(1);
        buf.insert_str("hello\nworld");
        assert_eq!(buf.line_count(), 2);
        assert_eq!(buf.line_col(), (2, 6));
        assert!(buf.dirty);

        buf.move_up();
        assert_eq!(buf.line_col(), (1, 6));

        buf.move_home();
        assert_eq!(buf.line_col(), (1, 1));

        buf.insert_str("hi ");
        assert_eq!(buf.content, "hi hello\nworld");

        buf.backspace();
        assert_eq!(buf.content, "hihello\nworld");
    }
}
