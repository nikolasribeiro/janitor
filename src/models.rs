use notify_rust::Notification;
use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf};
pub enum FileType {
    Temp,
    Other,
}
pub struct File {}
impl File {
    pub fn delete_file(
        file_path: &PathBuf,
        metadata: &Metadata,
        max_age_secs: u64,
        file_type: FileType,
    ) {
        println!("File {} found!", file_path.display());

        match file_type {
            FileType::Temp => {
                println!("Deleting {}...", file_path.display());
                fs::remove_file(file_path).ok();
            }
            FileType::Other => {
                if let Ok(modified_time) = metadata.modified() {
                    if let Ok(elapsed) = modified_time.elapsed() {
                        if elapsed.as_secs() > max_age_secs {
                            println!("Deleting {}...", file_path.display());
                            fs::remove_file(file_path).ok();
                        }
                    }
                }
            }
        }
    }
}
pub enum FolderType {
    Temp,
    Other,
}
pub struct Folder {}
impl Folder {
    pub fn create_and_move(
        path: &Path,
        target_subfolder: &str,
        file_path: &PathBuf,
    ) -> io::Result<()> {
        let target_dir = path.join(target_subfolder);
        println!("Creating folder: {target_subfolder}");
        fs::create_dir_all(&target_dir)?;

        let filename_os = file_path.file_name().unwrap();
        let target_file_path = target_dir.join(filename_os);

        if fs::rename(&file_path, &target_file_path).is_ok() {
            println!(
                "Moving {} into {}",
                filename_os.to_string_lossy(),
                target_subfolder
            );

            if target_subfolder != "Otros" {
                Notification::new()
                    .summary("Janitor")
                    .body(&format!(
                        "File {} moved to: {}",
                        filename_os.to_string_lossy(),
                        target_subfolder
                    ))
                    .timeout(std::time::Duration::from_secs(1))
                    .show()
                    .ok();
            }
        }
        Ok(())
    }
    pub fn delete_folder(
        file_path: &PathBuf,
        metadata: &Metadata,
        max_age_secs: u64,
        folder_type: FolderType,
    ) {
        println!("Temp folder {} found!", &file_path.display());

        match folder_type {
            FolderType::Temp => {
                println!("Deleting {}...", file_path.display());
                fs::remove_dir_all(file_path).ok();
            }
            FolderType::Other => {
                if let Ok(modified_time) = metadata.modified() {
                    if let Ok(elapsed) = modified_time.elapsed() {
                        if elapsed.as_secs() > max_age_secs {
                            println!("Deleting {}...", file_path.display());
                            fs::remove_dir_all(file_path).ok();
                        }
                    }
                }
            }
        }
    }
}
