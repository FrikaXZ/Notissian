use anyhow::{bail, Result};
use std::path::PathBuf;

pub fn validate_key(key: &str) -> Result<()> {
    if key.is_empty() {
        bail!("key must not be empty");
    }

    for segment in key.split('/') {
        if segment.is_empty() {
            bail!("key {key:?} has an empty segment");
        }

        for c in segment.chars() {
            let allowed = c.is_alphanumeric() || c == '-' || c == ' ' || c == '_' ;
            if !allowed {
            bail!("segment {segment:?} contains the caracter {c:?}, which is not allowed");
            }
        }
    }

    Ok(())
}

#[derive(Clone, Debug)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn path_for(&self, key: &str) -> Result<PathBuf> {
        validate_key(key)?;
        let file_name = format!("{key}.md");
        Ok(self.root.join(file_name))
    }

    pub async fn read(&self, key: &str) -> Result<String> {
        let path = self.path_for(key)?;
        let text = tokio::fs::read_to_string(&path).await?;
        Ok(text)
    }

    pub async fn write(&self, key: &str, content: &str) -> Result<()> {
        let path = self.path_for(key)?;
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(&path, content).await?;
        Ok(())
    }

    pub async fn delete(&self, key: &str) -> Result<()> {
        let path = self.path_for(key)?;
        tokio::fs::remove_file(&path).await?;
        Ok(())
    }

    pub async fn list(&self) -> Result<Vec<String>> {
        todo!()
    }

    
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_key_is_rejected() {
        assert!(validate_key("").is_err());
    }

    #[test]
    fn normal_key_is_accepted() {
        assert!(validate_key("welcome").is_ok());
    }

    #[test]
    fn dots_are_rejected() {
        assert!(validate_key("..").is_err());
        assert!(validate_key("../secret").is_err());
        assert!(validate_key("a.b").is_err());
    }

    #[test]
    fn backslash_and_colon_are_rejected() {
        assert!(validate_key("a\\b").is_err());
        assert!(validate_key("C:/x").is_err());
    }

    #[test]
    fn allowed_characters_are_accepted() {
        assert!(validate_key("Notes 2026/idea-1_a").is_ok());
    }

    #[test]
    fn path_for_adds_md_extension() {
        let store = Store::new("data/notes");
        let path = store.path_for("homelab/proxmox").unwrap();
        assert!(path.ends_with("homelab/proxmox.md"));
    }

    #[test]
    fn path_for_rejects_bad_keys() {
        let store = Store::new("data/notes");
        assert!(store.path_for("../secret").is_err());
    }

    #[tokio::test]
    async fn read_missing_key_is_error() {
        let store = Store::new("data/notes");
        assert!(store.read("does-not-exist").await.is_err());
    }

    #[tokio::test]
    async fn read_bad_key_is_error() {
        let store = Store::new("data/notes");
        assert!(store.read("../secret").await.is_err());
    }

    #[tokio::test]
    async fn write_then_read_roundtrip() {
        let dir = std::env::temp_dir().join("notissian-test");
        let store = Store::new(dir);
        store.write("homelab/proxmox", "hello").await.unwrap();
        let text = store.read("homelab/proxmox").await.unwrap();
        assert_eq!(text, "hello");
    }

    #[tokio::test]
    async fn delete_removes_the_note() {
        let dir = std::env::temp_dir().join("notissian-test-delete");
        let store = Store::new(dir);
        store.write("homelab/testing", "hello").await.unwrap();
        store.delete("homelab/testing").await.unwrap;
        assert!(store.read("homelab/testing").await.is_err());
    }

    #[tokio::test]
    async fn delete_bad_key_is_error() {
        todo!()
    }
}