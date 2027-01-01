use super::Repository;
use super::repository_error::RepositoryError;
use super::storage::Storage;
use crate::model::Inbox;
use futures::future::BoxFuture;
use std::cmp::Reverse;
use yew_chat::prelude::Message;

pub const INBOX_STORAGE_KEY: &str = "konnektoren_inbox";

/// Used as `Arc<dyn InboxRepositoryTrait>`, so methods return boxed futures instead of being `async fn`.
pub trait InboxRepositoryTrait: Send + Sync {
    fn save_inbox<'a>(
        &'a self,
        key: &'a str,
        inbox: &'a Inbox,
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;
    fn get_inbox<'a>(
        &'a self,
        key: &'a str,
    ) -> BoxFuture<'a, Result<Option<Inbox>, RepositoryError>>;
    fn delete_inbox<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<(), RepositoryError>>;
    fn merge_inbox<'a>(
        &'a self,
        key: &'a str,
        other: &'a Inbox,
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;
    fn add_message<'a>(
        &'a self,
        key: &'a str,
        message: Message,
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;
    fn mark_as_read<'a>(
        &'a self,
        key: &'a str,
        message_id: &'a str,
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;
}

#[derive(Debug, PartialEq)]
pub struct InboxRepository<S: Storage> {
    storage: S,
}

impl<S: Storage> InboxRepository<S> {
    pub fn new(storage: S) -> Self {
        Self { storage }
    }
}

impl<S: Storage + Send + Sync> Repository<Inbox> for InboxRepository<S> {
    async fn save(&self, key: &str, inbox: &Inbox) -> Result<(), RepositoryError> {
        self.storage
            .set(key, inbox)
            .await
            .map_err(|e| RepositoryError::StorageError(e.to_string()))
    }

    async fn get(&self, key: &str) -> Result<Option<Inbox>, RepositoryError> {
        match self.storage.get(key).await {
            Ok(Some(inbox)) => Ok(Some(inbox)),
            Ok(None) => Ok(None),
            Err(e) => Err(RepositoryError::StorageError(e.to_string())),
        }
    }

    async fn delete(&self, key: &str) -> Result<(), RepositoryError> {
        self.storage
            .remove(key)
            .await
            .map_err(|e| RepositoryError::StorageError(e.to_string()))
    }
}

impl<S: Storage + Send + Sync> InboxRepositoryTrait for InboxRepository<S> {
    fn save_inbox<'a>(
        &'a self,
        key: &'a str,
        inbox: &'a Inbox,
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        Box::pin(async move { Repository::save(self, key, inbox).await })
    }

    fn get_inbox<'a>(
        &'a self,
        key: &'a str,
    ) -> BoxFuture<'a, Result<Option<Inbox>, RepositoryError>> {
        Box::pin(async move { Repository::get(self, key).await })
    }

    fn delete_inbox<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<(), RepositoryError>> {
        Box::pin(async move { Repository::delete(self, key).await })
    }

    fn merge_inbox<'a>(
        &'a self,
        key: &'a str,
        other: &'a Inbox,
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        Box::pin(async move {
            let mut current = self.get_inbox(key).await?.unwrap_or_default();
            current.merge(other);
            self.save_inbox(key, &current).await
        })
    }

    fn add_message<'a>(
        &'a self,
        key: &'a str,
        message: Message,
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        Box::pin(async move {
            let mut inbox = self.get_inbox(key).await?.unwrap_or_default();
            inbox.messages.push(message);
            inbox
                .messages
                .sort_by_key(|message| Reverse(message.timestamp));
            self.save_inbox(key, &inbox).await
        })
    }

    fn mark_as_read<'a>(
        &'a self,
        key: &'a str,
        message_id: &'a str,
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        Box::pin(async move {
            let mut inbox = self.get_inbox(key).await?.unwrap_or_default();
            let read_messages = inbox.read_messages.get_or_insert_with(Vec::new);
            if !read_messages.contains(&message_id.to_string()) {
                read_messages.push(message_id.to_string());
            }
            self.save_inbox(key, &inbox).await
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::memory_storage::MemoryStorage;
    use wasm_bindgen_test::*;

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    #[cfg(test)]
    async fn test_inbox_repository() {
        let storage = MemoryStorage::default();
        let repo = InboxRepository::new(storage);
        let key = "test_inbox";

        // Test saving and retrieving an inbox
        let inbox = Inbox {
            messages: vec![Message {
                id: Some("1".to_string()),
                content: "Test message".to_string(),
                ..Default::default()
            }],
            read_messages: Some(vec!["1".to_string()]),
        };
        repo.save_inbox(key, &inbox).await.unwrap();

        let retrieved_inbox = repo.get_inbox(key).await.unwrap().unwrap();
        assert_eq!(retrieved_inbox.messages.len(), 1);
        assert_eq!(retrieved_inbox.messages[0].id, Some("1".to_string()));

        // Test merging inboxes
        let other_inbox = Inbox {
            messages: vec![Message {
                id: Some("2".to_string()),
                content: "Another message".to_string(),
                ..Default::default()
            }],
            read_messages: Some(vec!["2".to_string()]),
        };
        repo.merge_inbox(key, &other_inbox).await.unwrap();

        let merged_inbox = repo.get_inbox(key).await.unwrap().unwrap();
        assert_eq!(merged_inbox.messages.len(), 2);
        assert_eq!(merged_inbox.read_messages.as_ref().unwrap().len(), 2);

        // Test adding a message
        let new_message = Message {
            id: Some("3".to_string()),
            content: "New message".to_string(),
            ..Default::default()
        };
        repo.add_message(key, new_message).await.unwrap();

        let updated_inbox = repo.get_inbox(key).await.unwrap().unwrap();
        assert_eq!(updated_inbox.messages.len(), 3);
        assert_eq!(updated_inbox.messages[2].id, Some("3".to_string()));

        // Test marking a message as read
        repo.mark_as_read(key, "3").await.unwrap();

        let final_inbox = repo.get_inbox(key).await.unwrap().unwrap();
        assert_eq!(final_inbox.read_messages.as_ref().unwrap().len(), 3);
        assert!(
            final_inbox
                .read_messages
                .as_ref()
                .unwrap()
                .contains(&"3".to_string())
        );

        // Test deleting the inbox
        repo.delete_inbox(key).await.unwrap();
        assert!(repo.get_inbox(key).await.unwrap().is_none());
    }
}
