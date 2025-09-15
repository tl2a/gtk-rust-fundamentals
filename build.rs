use std::path::PathBuf;
use std::process::Command;

fn main() {
    // Tell cargo to rerun this script if any of these files change
    println!("cargo:rerun-if-changed=ui/");
    println!("cargo:rerun-if-changed=resources/");
    println!("cargo:rerun-if-changed=resources/gresource.xml");

    // Create resources/ui directory if it doesn't exist
    std::fs::create_dir_all("resources/ui").unwrap();

    // Compile Blueprint files
    let blueprint_files = std::fs::read_dir("ui") // 1️⃣ Read the "ui" directory
        .unwrap() // 2️⃣ Panic if directory read fails
        .filter_map(|entry| {
            // 3️⃣ Filter and transform directory entries
            let entry = entry.ok()?; // 4️⃣ Skip entries with errors
            let path = entry.path(); // 5️⃣ Get the full path
            if path.extension()? == "blp" {
                // 6️⃣ Check if file has .blp extension
                Some(path) // 7️⃣ Keep .blp files
            } else {
                None // 8️⃣ Skip other files
            }
        });

    for blueprint_file in blueprint_files {
        let ui_file = PathBuf::from("resources/ui") // 1️⃣ Create base path
            .join(blueprint_file.file_name().unwrap()) // 2️⃣ Add filename
            .with_extension("ui"); // 3️⃣ Change extension

        // Run blueprint-compiler
        let status = Command::new("blueprint-compiler")
            .args([
                "compile",
                blueprint_file.to_str().unwrap(),
                "--output",
                ui_file.to_str().unwrap(),
            ])
            .status()
            .expect("Failed to run blueprint-compiler");

        if !status.success() {
            panic!("Blueprint compilation failed");
        }
    }

    // Compile GResource file
    glib_build_tools::compile_resources(
        &["resources"],
        "resources/gresource.xml",
        "compiled.gresource",
    );
}
