use super::repository_error::RepositoryError;
use serde::{Deserialize, Serialize};

pub trait Repository<T: Serialize + for<'de> Deserialize<'de>> {
    fn save(
        &self,
        key: &str,
        value: &T,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
    fn get(&self, key: &str) -> impl Future<Output = Result<Option<T>, RepositoryError>> + Send;
    fn delete(&self, key: &str) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
