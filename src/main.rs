// #![windows_subsystem = "windows"]

use notify_rust::Notification;
use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::fs::Metadata;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

const ONE_WEEK_SECS: u64 = 60 * 60 * 24 * 7;
const DAY_SEC: u64 = 60 * 60 * 24;

enum FileType {
    Temp,
    Other,
}
struct File {}
impl File {
    fn delete_file(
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
enum FolderType {
    Temp,
    Other,
}
struct Folder {}
impl Folder {
    fn create_and_move(path: &Path, target_subfolder: &str, file_path: &PathBuf) -> io::Result<()> {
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
                        "Archivo {} movido a: {}",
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
    fn delete_folder(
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

fn organize_folder(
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

fn clean_old_files(path: &Path, max_age_secs: u64) -> io::Result<()> {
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
                    }
                    File::delete_file(&file_path, &metadata, max_age_secs, FileType::Other);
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

fn main() -> io::Result<()> {
    let user_profile = env::var("USERPROFILE").expect("User profile not found");
    let base_path = Path::new(&user_profile);

    let downloads_path = base_path.join("Downloads");
    let desktop_path = base_path.join("OneDrive").join("Escritorio");
    let pictures_path = base_path
        .join("OneDrive")
        .join("Imágenes")
        .join("Capturas de pantalla");
    let temp_path =
        Path::new(&env::var("TEMP").unwrap_or(String::from("C:\\Windows\\Temp"))).to_path_buf();

    let mut rules: HashMap<&str, &str> = HashMap::new();

    // Documents
    rules.insert("pdf", "Documentos/PDFs");
    rules.insert("docx", "Documentos/Word");
    rules.insert("doc", "Documentos/Word");
    rules.insert("odt", "Documentos/Word");
    rules.insert("xlsx", "Documentos/Excel");
    rules.insert("pptx", "Documentos/PowerPoint");
    rules.insert("ppt", "Documentos/PowerPoint");
    rules.insert("txt", "Documentos/Texto");
    rules.insert("dia", "Documentos/Diagramas");

    // Tech / Dev
    rules.insert("pkt", "Dev/Cisco");
    rules.insert("ovpn", "Dev/VPN");
    rules.insert("json", "Dev/Data");
    rules.insert("rs", "Dev/Code");
    rules.insert("js", "Dev/Code");
    rules.insert("xml", "Dev/Xml");
    rules.insert("csv", "Dev/Xml");
    rules.insert("db", "Dev/Databases");
    rules.insert("sql", "Dev/Databases");
    rules.insert("psql", "Dev/Databases");
    rules.insert("sqlite", "Dev/Databases");

    // Multimedia
    rules.insert("jpg", "Multimedia/Imagenes");
    rules.insert("jpeg", "Multimedia/Imagenes");
    rules.insert("png", "Multimedia/Imagenes");
    rules.insert("webp", "Multimedia/Imagenes");
    rules.insert("mp4", "Multimedia/Videos");
    rules.insert("mkv", "Multimedia/Videos");

    // Installers & ISOS
    rules.insert("exe", "Instaladores");
    rules.insert("msi", "Instaladores");
    rules.insert("iso", "ISOs");

    // Compressed
    rules.insert("zip", "Comprimidos");
    rules.insert("rar", "Comprimidos");
    rules.insert("7z", "Comprimidos");
    rules.insert("gz", "Comprimidos");

    let mut ignore_list: HashSet<&str> = HashSet::new();
    ignore_list.insert("crdownload"); // Chrome / Edge / Brave
    ignore_list.insert("part"); // Firefox
    ignore_list.insert("tmp"); // Genérico
    ignore_list.insert("download"); // Safari
    ignore_list.insert("ini"); // desktop.ini (archivos de sistema de Windows)

    println!("Janitor Pro is running...");

    Notification::new()
        .summary("Janitor")
        .body("El servicio de limpieza ha iniciado.")
        .show()
        .ok();

    println!("janitor is running. Press CTRL + C to stop it");

    loop {
        println!("Searching...");
        let _ = organize_folder(&downloads_path, &rules, &ignore_list);
        let _ = organize_folder(&desktop_path, &rules, &ignore_list);
        let _ = clean_old_files(&pictures_path, ONE_WEEK_SECS);
        let _ = clean_old_files(&temp_path, DAY_SEC);
        thread::sleep(Duration::from_secs(10));
    }
}
