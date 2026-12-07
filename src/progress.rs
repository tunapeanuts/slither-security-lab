use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::error::Error;
use std::io::ErrorKind;
use std::path::Path;

const FILENAME: &str = ".slither-lab-state.json";
const TEMP_FILENAME: &str = ".slither-lab-state.json.tmp";

#[derive(Default, Deserialize, Serialize)]
pub struct Progress {
    pub completed: BTreeSet<String>,
}

pub fn load(root: &Path) -> Result<Progress, Box<dyn Error>> {
    match std::fs::read(root.join(FILENAME)) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Progress::default()),
        Err(error) => Err(error.into()),
    }
}

pub fn save(root: &Path, progress: &Progress) -> Result<(), Box<dyn Error>> {
    let temporary = root.join(TEMP_FILENAME);
    let final_path = root.join(FILENAME);
    let mut bytes = serde_json::to_vec_pretty(progress)?;
    bytes.push(b'\n');
    std::fs::write(&temporary, bytes)?;
    std::fs::rename(temporary, final_path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn completion_survives_reload() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "slither-lab-progress-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir(&root).unwrap();
        let mut progress = Progress::default();
        progress.completed.insert("intro-version".to_owned());
        save(&root, &progress).unwrap();
        assert!(load(&root).unwrap().completed.contains("intro-version"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
