#!/usr/bin/env python3
"""
LLM Model Download Script
Downloads models for local inference using Hugging Face Hub
"""

import os
import shutil
from pathlib import Path
from huggingface_hub import snapshot_download

def download_model():
    """Download LLM model for local inference"""

    print("🤖 Downloading LLM model for local inference...")
    print("📥 Model: microsoft/DialoGPT-small")
    print("📂 Download directory: ./models")

    # Model configuration
    model_id = "microsoft/DialoGPT-small"
    local_dir = "./models"

    # Create models directory
    os.makedirs(local_dir, exist_ok=True)

    try:
        # Download model files
        print("🔍 Fetching model files...")
        snapshot_download(
            repo_id=model_id,
            local_dir=local_dir,
            local_files_only=False
        )

        print("✅ Model downloaded successfully!")
        print(f"📂 Files saved in: {local_dir}")

        # List downloaded files
        model_files = list(Path(local_dir).rglob("*"))
        print(f"📊 Downloaded {len(model_files)} files:")
        for file in sorted(model_files):
            if file.is_file():
                size_mb = file.stat().st_size / (1024 * 1024)
                print("   • {} ({:.1f} MB)".format(file.name, size_mb))
    except Exception as e:
        print(f"❌ Download failed: {e}")
        print("🔄 Falling back to alternative model...")

        # Try smaller model as fallback
        try:
            model_id = "distilgpt2"
            print(f"📥 Trying alternative model: {model_id}")

            snapshot_download(
                repo_id=model_id,
                local_dir=local_dir,
                local_files_only=False
            )

            print("✅ Alternative model downloaded successfully!")

        except Exception as e2:
            print(f"❌ Alternative download also failed: {e2}")
            print("💡 Please check your internet connection and try again.")

if __name__ == "__main__":
    download_model()
    print("🎯 Ready for local LLM inference!")
