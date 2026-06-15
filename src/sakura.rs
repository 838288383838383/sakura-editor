use std::process::Command;

pub struct SakuraIntegration {
    sakura_path: String,
}

impl SakuraIntegration {
    pub fn new() -> Self {
        Self {
            sakura_path: "sak".to_string(),
        }
    }

    pub fn install_extension(&self, name: &str) -> anyhow::Result<String> {
        let output = Command::new(&self.sakura_path)
            .args(["install", name])
            .output()?;

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn list_extensions(&self) -> anyhow::Result<Vec<String>> {
        let output = Command::new(&self.sakura_path)
            .args(["list"])
            .output()?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.lines().map(|s| s.to_string()).collect())
    }

    pub fn update_extensions(&self) -> anyhow::Result<String> {
        let output = Command::new(&self.sakura_path)
            .args(["update"])
            .output()?;

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn get_pet_status(&self) -> anyhow::Result<String> {
        let output = Command::new(&self.sakura_path)
            .args(["pet", "status"])
            .output()?;

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn feed_pet(&self) -> anyhow::Result<String> {
        let output = Command::new(&self.sakura_path)
            .args(["pet", "feed"])
            .output()?;

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
}
