use serde::{Deserialize, Serialize};

/// 引用格式枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CitationStyle {
    Gb7714,
    Apa,
    Mla,
}

impl CitationStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            CitationStyle::Gb7714 => "gb7714",
            CitationStyle::Apa => "apa",
            CitationStyle::Mla => "mla",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "gb7714" => Some(CitationStyle::Gb7714),
            "apa" => Some(CitationStyle::Apa),
            "mla" => Some(CitationStyle::Mla),
            _ => None,
        }
    }
}

/// 项目状态枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ProjectStatus {
    Drafting,
    Reviewing,
    Completed,
}

/// 大纲节点状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum OutlineNodeStatus {
    Pending,
    Writing,
    Done,
}