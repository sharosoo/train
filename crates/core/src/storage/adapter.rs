use std::collections::HashMap;
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    Backend(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Backend(detail) => write!(f, "secure storage backend error: {detail}"),
        }
    }
}

impl Error for StorageError {}

pub trait SecureStorageAdapter {
    fn read_secret(&self, namespace: &str, key: &str) -> Result<Option<String>, StorageError>;

    fn write_secret(&mut self, namespace: &str, key: &str, value: &str)
        -> Result<(), StorageError>;

    fn delete_secret(&mut self, namespace: &str, key: &str) -> Result<(), StorageError>;
}

#[derive(Debug, Default, Clone)]
pub struct MemorySecureStorage {
    entries: HashMap<(String, String), String>,
}

impl MemorySecureStorage {
    pub fn seed(&mut self, namespace: &str, key: &str, value: &str) {
        self.entries
            .insert((namespace.to_string(), key.to_string()), value.to_string());
    }

    pub fn read_raw(&self, namespace: &str, key: &str) -> Option<&str> {
        self.entries
            .get(&(namespace.to_string(), key.to_string()))
            .map(String::as_str)
    }
}

impl SecureStorageAdapter for MemorySecureStorage {
    fn read_secret(&self, namespace: &str, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self
            .entries
            .get(&(namespace.to_string(), key.to_string()))
            .cloned())
    }

    fn write_secret(
        &mut self,
        namespace: &str,
        key: &str,
        value: &str,
    ) -> Result<(), StorageError> {
        self.entries
            .insert((namespace.to_string(), key.to_string()), value.to_string());
        Ok(())
    }

    fn delete_secret(&mut self, namespace: &str, key: &str) -> Result<(), StorageError> {
        self.entries
            .remove(&(namespace.to_string(), key.to_string()));
        Ok(())
    }
}
