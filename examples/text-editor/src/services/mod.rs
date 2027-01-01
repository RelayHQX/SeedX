pub mod fs_service;
pub mod platform_service;

pub use fs_service::{FileEntry, list_directory, read_text_file, write_text_file};
pub use platform_service::{
    copy_active_buffer, open_file_dialog, open_folder_dialog, paste_into_active_buffer,
    reveal_active_file, save_active_or_prompt, save_as_dialog,
};
