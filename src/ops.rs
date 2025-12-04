use crate::models::{File, FileType, Folder, FolderType};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::Path;

pub fn organize_folder(
    path: &Path,
    rules: &HashMap<&str, &str>,
    ignore_list: &HashSet<&str>,
) -> io::Result<()> {
    println!("Searching on folder: {}", path.display());

    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    for entry_result in entries {
        if let Ok(entry) = entry_result {
            let metadata = entry.metadata()?;
            let file_path = entry.path();

            if metadata.is_file() {
                println!("File {} found!", file_path.display());
                if let Some(extension) = file_path.extension().and_then(|s| s.to_str()) {
                    let ext_lower = extension.to_lowercase();
                    if ignore_list.contains(ext_lower.as_str()) {
                        println!("Ignoring active download: {}", file_path.display());
                        continue;
                    }

                    if let Some(&target_subfolder) = rules.get(ext_lower.as_str()) {
                        Folder::create_and_move(path, target_subfolder, &file_path)?;
                    } else {
                        Folder::create_and_move(path, "Otros", &file_path)?;
                    }
                }
            }

            if metadata.is_dir() {
                let folder_name_os = file_path.file_name().unwrap();
                let folder_name = folder_name_os.to_string_lossy();

                if folder_name == "Carpetas" || folder_name == "Otros" {
                    continue;
                }

                let is_known_folder = rules
                    .values()
                    .any(|rule_path| rule_path.starts_with(folder_name.as_ref()));

                if is_known_folder {
                    println!("Skipping system folder {}", folder_name);
                    continue;
                }

                println!("Unknown folder found: {}", folder_name);
                Folder::create_and_move(path, "Carpetas", &file_path)?;
            }
        }
    }
    Ok(())
}

pub fn clean_old_files(path: &Path, max_age_secs: u64) -> io::Result<()> {
    println!("Cleaning old files on {}", path.display());

    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    for entry_result in entries {
        if let Ok(entry) = entry_result {
            let file_path = entry.path();

            if let Ok(metadata) = entry.metadata() {
                if metadata.is_file() {
                    if path.ends_with("Temp") {
                        File::delete_file(&file_path, &metadata, max_age_secs, FileType::Temp);
                    } else {
                        File::delete_file(&file_path, &metadata, max_age_secs, FileType::Other);
                    }
                }

                if metadata.is_dir() {
                    if path.ends_with("Temp") {
                        Folder::delete_folder(
                            &file_path,
                            &metadata,
                            max_age_secs,
                            FolderType::Temp,
                        );
                    } else {
                        Folder::delete_folder(
                            &file_path,
                            &metadata,
                            max_age_secs,
                            FolderType::Other,
                        );
                    }
                }
            }
        }
    }
    Ok(())
}
