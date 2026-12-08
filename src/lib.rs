#![forbid(unsafe_code)]
//! SigmaOS-aks: Azure Kubernetes Service model.
//!
//! Real implementation: clusters, nodes, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cluster {
    pub id: String,
    pub name: String,
    pub region: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub cluster_id: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AksError {
    EmptyClusterName,
    DuplicateCluster(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AksError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyClusterName => write!(f, "cluster name must not be empty"),
            Self::DuplicateCluster(id) => write!(f, "duplicate cluster {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AksError {}

pub struct Aks {
    pub name: String,
    clusters: BTreeMap<String, Cluster>,
    nodes: BTreeMap<String, Node>,
}

impl Aks {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            clusters: BTreeMap::new(),
            nodes: BTreeMap::new(),
        }
    }

    pub fn add_cluster(&mut self, c: Cluster) -> Result<(), AksError> {
        if c.name.trim().is_empty() {
            return Err(AksError::EmptyClusterName);
        }
        let id = c.id.clone();
        if self.clusters.contains_key(&id) {
            return Err(AksError::DuplicateCluster(id.clone()));
        }
        self.clusters.insert(id, c);
        Ok(())
    }

    pub fn cluster_count(&self) -> usize {
        self.clusters.len()
    }

    pub fn get_cluster(&self, id: &str) -> Option<&Cluster> {
        self.clusters.get(id)
    }

    pub fn add_node(&mut self, n: Node) {
        self.nodes.insert(n.id.clone(), n);
    }

    pub fn get_node(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id)
    }
    /// Iterate all cluster entries in id-sorted order.
    pub fn cluster_items(&self) -> impl Iterator<Item = &Cluster> {
        self.clusters.values()
    }
    /// Iterate all node entries in id-sorted order.
    pub fn node_items(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.clusters.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.region)].join("\t")
            ));
        }
        for e in self.nodes.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.cluster_id), flat(&e.status)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AksError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AksError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AksError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_cluster(Cluster {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        region: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_node(Node {
                        id: v[0].to_string(),
                        cluster_id: v[1].to_string(),
                        status: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = Aks::new("Aks");
        assert_eq!(a.name, "Aks");
        assert_eq!(a.cluster_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = Aks::new("Aks");
        let cluster = Cluster {
            id: "c1".into(),
            name: "prod".into(),
            region: "eastus".into(),
        };
        a.add_cluster(cluster).unwrap();
        assert_eq!(a.cluster_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = Aks::new("Aks");
        let cluster = Cluster {
            id: "x".into(),
            name: "".into(),
            region: "x".into(),
        };
        assert!(a.add_cluster(cluster).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = Aks::new("Aks");
        let cluster = Cluster {
            id: "x".into(),
            name: "X".into(),
            region: "x".into(),
        };
        a.add_cluster(cluster).unwrap();
        let cluster2 = Cluster {
            id: "x".into(),
            name: "X".into(),
            region: "x".into(),
        };
        assert!(a.add_cluster(cluster2).is_err());
    }
}
