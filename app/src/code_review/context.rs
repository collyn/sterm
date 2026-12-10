use crate::code_review::diff_state::{DiffLineType, FileDiff};
use std::collections::HashMap;
use warp_editor::render::model::LineCount;

cfg_if::cfg_if! {
    if #[cfg(feature = "local_fs")] {
        use std::path::Path;
        use crate::code_review::{diff_state::DiffMode, DiffSetScope};
        use warpui::{AppContext, ModelHandle};
    }
}


/// Creates attachment reference and key for a set of changes based on scope and diff mode
#[cfg(feature = "local_fs")]
pub fn create_attachment_reference_and_key(
    scope: &DiffSetScope,
    diff_mode: &DiffMode,
    main_branch_name: Option<&str>,
    repo_path: &Path,
) -> (String, String) {
    match scope {
        DiffSetScope::All => {
            let diff_set_description = match diff_mode {
                DiffMode::Head => "uncommitted changes".to_string(),
                DiffMode::MainBranch => {
                    let main_branch = main_branch_name.unwrap_or("main");
                    format!("diffset against {main_branch}")
                }
                DiffMode::OtherBranch(branch_name) => {
                    format!("diffset against {branch_name}")
                }
            };
            let key = diff_set_description.clone();
            (format!("<change:{key}>"), key)
        }
        DiffSetScope::File(file_path) => {
            let relative_path = if file_path.is_absolute() {
                file_path
                    .strip_prefix(repo_path)
                    .unwrap_or(file_path)
                    .to_path_buf()
            } else {
                file_path.clone()
            };
            let key = relative_path.display().to_string();
            (format!("<change:{key}>"), key)
        }
    }
}

