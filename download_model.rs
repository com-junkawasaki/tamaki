use hf_hub::{api::sync::Api, Repo, RepoType};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🤖 Downloading LLM model for local inference...");

    // Model configuration
    let model_id = "microsoft/DialoGPT-small";
    let revision = "main";

    println!("📥 Model: {}", model_id);
    println!("🔖 Revision: {}", revision);
    println!("📂 Download directory: ./models");

    // Create API instance
    let api = Api::new()?;

    // Create repo reference
    let repo = api.repo(Repo::with_revision(
        model_id.to_string(),
        RepoType::Model,
        revision.to_string()
    ));

    // Create models directory
    std::fs::create_dir_all("./models")?;

    // Download model files
    println!("🔍 Fetching model files...");

    // Get all files in the repo
    let files = repo.info()?.files;

    for file_info in files {
        let file_name = file_info.name;
        let file_path = Path::new(&file_name);

        // Only download essential files
        if file_name.ends_with(".json") ||
           file_name.ends_with(".bin") ||
           file_name.ends_with(".model") ||
           file_name == "config.json" ||
           file_name == "pytorch_model.bin" ||
           file_name == "tokenizer.json" {

            println!("⬇️  Downloading: {}", file_name);

            let local_path = repo.get(&file_name)?;
            let target_path = Path::new("./models").join(file_name);

            // Copy to models directory
            std::fs::create_dir_all(target_path.parent().unwrap())?;
            std::fs::copy(local_path, target_path)?;
        }
    }

    println!("✅ Model downloaded successfully!");
    println!("📂 Files saved in: ./models/");
    println!("🎯 Ready for local LLM inference!");

    Ok(())
}
