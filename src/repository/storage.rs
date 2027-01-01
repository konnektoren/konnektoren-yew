use super::storage_error::StorageError;
use serde::{Deserialize, Serialize};

pub trait Storage: Clone + PartialEq + Send + Sync + 'static {
    fn get<T: for<'de> Deserialize<'de> + Sync>(
        &self,
        key: &str,
    ) -> impl Future<Output = Result<Option<T>, StorageError>> + Send;
    fn set<T: Serialize + Sync>(
        &self,
        key: &str,
        value: &T,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;
    fn remove(&self, key: &str) -> impl Future<Output = Result<(), StorageError>> + Send;
}
