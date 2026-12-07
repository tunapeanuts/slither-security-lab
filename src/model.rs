use crate::i18n::Text;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Tutorial,
    Challenge,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Tutorial => t!("Tutorial", "チュートリアル"),
            Self::Challenge => t!("Lesson", "課題"),
        }
    }
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Expected {
    Version,
    Detectors,
    Finding,
    Clean,
}

#[derive(Clone, Deserialize)]
pub struct Step {
    pub id: String,
    pub phase: Phase,
    pub title: Text,
    pub instruction: Text,
    pub target: Option<String>,
    pub solc: Option<String>,
    pub sample: Option<String>,
    pub explanation: Text,
    pub detector: Option<String>,
    pub expected: Expected,
}

impl Step {
    /// Where this step's commands run: the directory of its target file.
    pub fn workdir(&self, root: &std::path::Path) -> std::path::PathBuf {
        self.target
            .as_deref()
            .and_then(|path| std::path::Path::new(path).parent())
            .map(|path| root.join(path))
            .unwrap_or_else(|| root.to_path_buf())
    }

    /// The command that should clear this step.
    pub fn reference_command(&self) -> String {
        let file = self
            .target
            .as_deref()
            .and_then(|path| std::path::Path::new(path).file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let detector = self.detector.as_deref().unwrap_or("");
        match self.expected {
            Expected::Version => "slither --version".to_owned(),
            Expected::Detectors => "slither --list-detectors".to_owned(),
            Expected::Finding | Expected::Clean => format!("slither {file} --detect {detector}"),
        }
    }
}
