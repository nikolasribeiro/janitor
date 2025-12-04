// #![windows_subsystem = "windows"]
mod models;
mod ops;

use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::io;
use std::path::Path;
use std::thread;
use std::time::Duration;

use notify_rust::Notification;

use crate::ops::clean_old_files;
use crate::ops::organize_folder;

const ONE_WEEK_SECS: u64 = 60 * 60 * 24 * 7;
const DAY_SEC: u64 = 60 * 60 * 24;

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
