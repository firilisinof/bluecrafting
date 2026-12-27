use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialRequest {
    // a local, zero-based elevation. none means all included positions
    pub layer: Option<u32>,
    // cycle to the next affected location without sending millions of keys
    pub after: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemTotal {
    pub id: String,
    pub name: String,
    pub total: u64,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum NoticeKind {
    Unknown,
    Survival,
    Split,
    InPlace,
    FromBelow,
    Flowing,
    Waterlogged,
}

impl NoticeKind {
    pub fn incomplete(self) -> bool {
        matches!(self, Self::Unknown | Self::Survival | Self::Split)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub kind: NoticeKind,
    pub id: String,
    pub name: String,
    pub key: u32,
    pub multiple: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Materials {
    pub items: Vec<ItemTotal>,
    pub notices: Vec<Notice>,
}
