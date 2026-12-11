use crate::i18n::Text;
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// A group of lessons: the basics first, then one chapter per impact level
/// in the order Slither ranks them, and last the challenges that test them.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Chapter {
    Basics,
    High,
    Medium,
    Low,
    Informational,
    Optimization,
    Challenge,
}

impl Chapter {
    pub const ALL: [Chapter; 7] = [
        Self::Basics,
        Self::High,
        Self::Medium,
        Self::Low,
        Self::Informational,
        Self::Optimization,
        Self::Challenge,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Basics => t!("Basics", "入門"),
            Self::High => "High",
            Self::Medium => "Medium",
            Self::Low => "Low",
            Self::Informational => "Informational",
            Self::Optimization => "Optimization",
            Self::Challenge => t!("Challenge", "腕試し"),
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
            Self::Challenge => "challenge",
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
    /// Name every detector of `impact` that reports on the target, with
    /// `answer DETECTOR…`.
    Answer,
    /// Edit a working copy of the target until Slither reports nothing of
    /// `impact`, keeping the functions in `keep`.
    Fix,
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
    /// For challenges: the impact levels they are about, as Slither names
    /// them. The final challenge covers more than one.
    #[serde(default)]
    pub impact: Vec<String>,
    /// For `answer` steps: the detectors to name.
    #[serde(default)]
    pub answer: Vec<String>,
    /// For `fix` steps: functions the fix must keep.
    #[serde(default)]
    pub keep: Vec<String>,
    /// For `fix` steps: a fix that clears it, shown with `solution`.
    #[serde(default)]
    pub solution: Option<String>,
}

/// Where working copies of challenge files live, under the repository root.
pub const WORK_DIR: &str = ".slither-lab-work";

impl Step {
    /// The file this step works on: the target itself, or for a `fix` step
    /// the learner's working copy of it, kept outside the lessons.
    pub fn file(&self, root: &Path) -> Option<PathBuf> {
        let target = Path::new(self.target.as_deref()?);
        if self.expected != Expected::Fix {
            return Some(root.join(target));
        }
        let lesson = target.parent()?.file_name()?;
        Some(root.join(WORK_DIR).join(lesson).join(target.file_name()?))
    }

    /// The impact levels a challenge is about: High unless the catalog says.
    pub fn impacts(&self) -> Vec<&str> {
        if self.impact.is_empty() {
            vec!["High"]
        } else {
            self.impact.iter().map(String::as_str).collect()
        }
    }

    /// The impact levels for messages: "High", or "High / Medium / Low".
    pub fn impact_label(&self) -> String {
        self.impacts().join(" / ")
    }

    /// Where this step's commands run: the directory of the file it works on.
    pub fn workdir(&self, root: &Path) -> PathBuf {
        self.file(root)
            .and_then(|file| file.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| root.to_path_buf())
    }

    /// The command that should clear this step.
    pub fn reference_command(&self) -> String {
        let file = self
            .target
            .as_deref()
            .and_then(|path| Path::new(path).file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let detector = self.detector.as_deref().unwrap_or("");
        match self.expected {
            Expected::Version => "slither --version".to_owned(),
            Expected::Detectors => "slither --list-detectors".to_owned(),
            Expected::Finding | Expected::Clean => format!("slither {file} --detect {detector}"),
            Expected::Answer => format!("answer {}", self.answer.join(" ")),
            Expected::Fix => format!("slither {file}"),
        }
    }
}
