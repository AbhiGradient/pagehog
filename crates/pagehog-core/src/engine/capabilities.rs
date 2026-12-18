use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Inspect,
    RenderPage,
    ExtractText,
    Merge,
    ExtractPages,
    ReorderPages,
    RotatePages,
    DeletePages,
    NUp,
    WriteAnnotations,
    Encrypt,
    Decrypt,
    Repair,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Support {
    None,
    Partial,
    Full,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Capabilities(BTreeMap<Operation, Support>);

impl Capabilities {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, operation: Operation, support: Support) -> Self {
        self.0.insert(operation, support);
        self
    }

    pub fn get(&self, operation: Operation) -> Support {
        self.0.get(&operation).copied().unwrap_or(Support::None)
    }

    pub fn supports(&self, operation: Operation) -> bool {
        self.get(operation) != Support::None
    }
}
