use crate::i18n::Text;
use serde::Deserialize;

/// A group of lessons: the basics first, then one chapter per impact level
/// in the order Slither ranks them.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Chapter {
    Basics,
    High,
    Medium,
    Low,
    Informational,
    Optimization,
}

impl Chapter {
    pub const ALL: [Chapter; 6] = [
        Self::Basics,
        Self::High,
        Self::Medium,
        Self::Low,
        Self::Informational,
        Self::Optimization,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Basics => t!("Basics", "入門"),
            Self::High => "High",
            Self::Medium => "Medium",
            Self::Low => "Low",
            Self::Informational => "Informational",
            Self::Optimization => "Optimization",
        }
    }

    /// The name typed after `chapter`, `steps` and `trophy`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Basics => "basics",
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::Informational => "informational",
            Self::Optimization => "optimization",
        }
    }

    /// Finds a chapter from its key, its label or the start of either.
    pub fn find(name: &str) -> Option<Self> {
        let name = name.to_lowercase();
        if name.is_empty() {
            return None;
        }
        Self::ALL.into_iter().find(|chapter| {
            chapter.key().starts_with(&name) || chapter.label().to_lowercase().starts_with(&name)
        })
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
    pub chapter: Chapter,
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
