use std::thread;
use std::time::Duration;
use std::{collections::HashMap, fs, io, path::Path};

fn main() -> io::Result<()> {
    let mut rules: HashMap<&str, &str> = HashMap::new();

    rules.insert("txt", "documents");
    rules.insert("md", "documents");
    rules.insert("pdf", "documents");

    rules.insert("jpg", "images");
    rules.insert("png", "images");
    rules.insert("svg", "images");

    rules.insert("rs", "code");
    rules.insert("js", "code");
    rules.insert("ts", "code");

    println!("janitor is running. Press CTRL + C to stop it");

    loop {
        println!("Searching...");
        let entries = fs::read_dir(".")?;
        for entry_result in entries {
            let entry = entry_result?;
            let metadata = entry.metadata()?;
            let path = entry.path();

            if metadata.is_file() {
                if let Some(extension) = path.extension().and_then(|s| s.to_str()) {
                    if let Some(target_dir_name) = rules.get(extension) {
                        println!("Processing... {:?}", path.display());

                        fs::create_dir_all(target_dir_name)?;

                        let filename = path.file_name().unwrap();
                        let target_path = Path::new(target_dir_name).join(filename);

                        fs::rename(&path, &target_path)?;

                        println!(
                            "Moved to {}/{}",
                            target_dir_name,
                            filename.to_string_lossy()
                        );
                    }
                }
            } else if metadata.is_dir() {
                continue;
            }
        }

        thread::sleep(Duration::from_secs(2));
    }
}
