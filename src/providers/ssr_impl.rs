use crate::model::{Inbox, Settings};
use crate::providers::{
    CertificatesContext, InboxContext, ProfileContext, RepositoryContext, SessionContext,
    SettingsContext,
};
use crate::repository::{
    CertificateRepositoryTrait, InboxRepositoryTrait, ProfileRepositoryTrait,
    SessionRepositoryTrait, SettingsRepositoryTrait,
};
use konnektoren_core::certificates::CertificateData;
use konnektoren_core::prelude::{PlayerProfile, Session};
use std::sync::Arc;
use yew::prelude::*;

#[cfg(feature = "ssr")]
pub mod ssr_impl {
    use super::*;
    use crate::repository::{
        CERTIFICATE_STORAGE_KEY, INBOX_STORAGE_KEY, PROFILE_STORAGE_KEY, RepositoryError,
        SESSION_STORAGE_KEY, SETTINGS_STORAGE_KEY,
    };
    use futures::future::BoxFuture;

    // Dummy struct that implements all repository traits
    pub struct DummyRepository;

    impl CertificateRepositoryTrait for DummyRepository {
        fn save_certificates<'a>(
            &'a self,
            _: &'a str,
            _: &'a Vec<CertificateData>,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn get_certificates<'a>(
            &'a self,
            _: &'a str,
        ) -> BoxFuture<'a, Result<Option<Vec<CertificateData>>, RepositoryError>> {
            Box::pin(async move { Ok(Some(vec![])) })
        }
        fn delete_certificates<'a>(
            &'a self,
            _: &'a str,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn add_certificate<'a>(
            &'a self,
            _: &'a str,
            _: CertificateData,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn list_certificates<'a>(
            &'a self,
            _: &'a str,
        ) -> BoxFuture<'a, Result<Vec<CertificateData>, RepositoryError>> {
            Box::pin(async move { Ok(vec![]) })
        }
    }

    impl SettingsRepositoryTrait for DummyRepository {
        fn save_settings<'a>(
            &'a self,
            _: &'a str,
            _: &'a Settings,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn get_settings<'a>(
            &'a self,
            _: &'a str,
        ) -> BoxFuture<'a, Result<Option<Settings>, RepositoryError>> {
            Box::pin(async move { Ok(Some(Settings::default())) })
        }
        fn delete_settings<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
    }

    impl ProfileRepositoryTrait for DummyRepository {
        fn save_profile<'a>(
            &'a self,
            _: &'a str,
            _: &'a PlayerProfile,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn get_profile<'a>(
            &'a self,
            _: &'a str,
        ) -> BoxFuture<'a, Result<Option<PlayerProfile>, RepositoryError>> {
            Box::pin(async move { Ok(Some(PlayerProfile::default())) })
        }
        fn delete_profile<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn update_profile<'a>(
            &'a self,
            _: &'a str,
            _: &'a PlayerProfile,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
    }

    impl InboxRepositoryTrait for DummyRepository {
        fn save_inbox<'a>(
            &'a self,
            _: &'a str,
            _: &'a Inbox,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn get_inbox<'a>(
            &'a self,
            _: &'a str,
        ) -> BoxFuture<'a, Result<Option<Inbox>, RepositoryError>> {
            Box::pin(async move { Ok(Some(Inbox::default())) })
        }
        fn delete_inbox<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn merge_inbox<'a>(
            &'a self,
            _: &'a str,
            _: &'a Inbox,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn add_message<'a>(
            &'a self,
            _: &'a str,
            _: yew_chat::prelude::Message,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn mark_as_read<'a>(
            &'a self,
            _: &'a str,
            _: &'a str,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
    }

    impl SessionRepositoryTrait for DummyRepository {
        fn save_session<'a>(
            &'a self,
            _: &'a str,
            _: &'a Session,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn get_session<'a>(
            &'a self,
            _: &'a str,
        ) -> BoxFuture<'a, Result<Option<Session>, RepositoryError>> {
            Box::pin(async move { Ok(Some(Session::default())) })
        }
        fn delete_session<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
        fn update_session<'a>(
            &'a self,
            _: &'a str,
            _: &'a Session,
        ) -> BoxFuture<'a, Result<(), RepositoryError>> {
            Box::pin(async move { Ok(()) })
        }
    }

    pub fn certificate_repository() -> Arc<dyn CertificateRepositoryTrait> {
        Arc::new(DummyRepository) as Arc<dyn CertificateRepositoryTrait>
    }

    pub fn settings_repository() -> Arc<dyn SettingsRepositoryTrait> {
        Arc::new(DummyRepository) as Arc<dyn SettingsRepositoryTrait>
    }

    pub fn profile_repository() -> Arc<dyn ProfileRepositoryTrait> {
        Arc::new(DummyRepository) as Arc<dyn ProfileRepositoryTrait>
    }

    pub fn inbox_repository() -> Arc<dyn InboxRepositoryTrait> {
        Arc::new(DummyRepository) as Arc<dyn InboxRepositoryTrait>
    }

    pub fn session_repository() -> Arc<dyn SessionRepositoryTrait> {
        Arc::new(DummyRepository) as Arc<dyn SessionRepositoryTrait>
    }
}
